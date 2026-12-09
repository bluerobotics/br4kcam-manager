<template>
  <div
    v-if="suggestions.length > 0"
    class="mx-6 mt-4 rounded-[6px] border border-[#4fc3f788] bg-[#1a3a52] px-3 py-2 text-[#b3e5fc]"
  >
    <div class="text-sm">
      Select the cameras to switch. The cameras you do not select keep their codec, and you are not asked again.
    </div>
    <BlueCheckbox
      v-for="suggestion in suggestions"
      :key="suggestion.uuid"
      v-model="suggestion.selected"
      :name="`codec-suggestion-${suggestion.uuid}`"
      :label="`${suggestion.name}: switch to ${suggestion.codec === 'H265' ? 'H.265' : 'H.264'}`"
      :info-tooltip="suggestion.why"
      :disabled="disabled"
      theme="dark"
    />
    <div class="flex justify-end">
      <BlueButton
        density="compact"
        variant="filled"
        theme="dark"
        :disabled="disabled"
        @click="apply"
      >
        Apply
      </BlueButton>
    </div>
  </div>
</template>

<script setup lang="ts">
import { BlueButton, BlueCheckbox } from '@bluerobotics/bluevue'
import { ref, watch } from 'vue'
import type { Camera } from '@/bindings/mcm_client'
import { backendClient } from '@/utils/backendClient'

const props = defineProps<{
  cameras: Camera[]
  disabled: boolean
}>()

type Codec = 'H264' | 'H265'
type H265Support = {
  supported: boolean
  reason: string | null
  enabled: boolean
  codec: Codec | null
  kept: boolean
}
type Suggestion = { uuid: string, name: string, codec: Codec, why: string, selected: boolean }

// Cockpit plays the stream through WebRTC in this same browser, so it must decode H.265.
const browserSupportsH265 = (() => {
  try {
    return RTCRtpReceiver.getCapabilities('video')?.codecs
      .some((codec) => codec.mimeType.toLowerCase() === 'video/h265') ?? false
  } catch {
    return false
  }
})()

const suggestions = ref<Suggestion[]>([])

/** The codec to suggest for a camera, with the reason, or null when its codec is fine. */
function suggest(support: H265Support): { codec: Codec, why: string } | null {
  if (support.kept) return null
  if (support.codec === 'H264' && support.supported && browserSupportsH265) {
    return { codec: 'H265', why: 'H.265 gives better image quality at the same bitrate.' }
  }
  if (support.codec === 'H265' && !(support.supported && browserSupportsH265)) {
    return { codec: 'H264', why: support.reason ?? 'This browser cannot play H.265.' }
  }
  return null
}

let generation = 0
const refresh = async (): Promise<void> => {
  const current = ++generation
  suggestions.value = []
  if (props.disabled) return

  const found: Suggestion[] = []
  for (const camera of props.cameras) {
    try {
      const support = await backendClient.request(
        'POST', '/camera/control', { camera_uuid: camera.uuid, action: 'getH265Support' },
      ) as H265Support
      const suggestion = suggest(support)
      if (suggestion) found.push({ uuid: camera.uuid, name: camera.hostname, ...suggestion, selected: true })
    } catch (error) {
      console.debug(`Codec check failed for ${camera.hostname}:`, (error as Error).message)
    }
  }
  if (current === generation) suggestions.value = found
}

// Re-check when the cameras change, and when the camera is usable again (after reboots or the switch overlay).
watch(() => [props.cameras.map((camera) => camera.uuid).join(), props.disabled], refresh, { immediate: true })

const apply = async (): Promise<void> => {
  const chosen = suggestions.value
  suggestions.value = []
  // One camera at a time. Progress and errors come through the backend's camera UI overlay.
  for (const { uuid, name, codec, selected } of chosen) {
    const action = !selected ? 'keepCodec' : codec === 'H265' ? 'setH265' : 'setH264'
    await backendClient
      .request('POST', '/camera/control', { camera_uuid: uuid, action })
      .catch((error) => console.error(`${action} failed for ${name}:`, error.message))
  }
  refresh()
}
</script>
