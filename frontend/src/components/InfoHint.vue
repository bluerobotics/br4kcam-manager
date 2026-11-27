<template>
  <!-- A real button: click or tap opens it (hover has no touch twin), Escape and an outside click
       close it. The browser owns that through popover="auto". -->
  <span
    ref="anchorRef"
    class="inline-flex shrink-0 items-center"
  >
    <button
      v-bind="activatorProps"
      type="button"
      class="info-hint-button"
      :aria-label="`Help: ${label}`"
      :aria-expanded="isOpen"
    >
      <BlueIcon
        name="mdi-information-outline"
        :size="16"
      />
    </button>
    <div
      :id="popoverId"
      ref="popoverRef"
      popover="auto"
      class="bluevue-popover"
      :style="floatingStyles"
      @toggle="onToggle"
    >
      <div
        role="dialog"
        :aria-label="`Help: ${label}`"
        class="bluevue-elevation-5 info-hint-card"
        :class="isPositioned ? 'opacity-100' : 'opacity-0'"
      >
        <p
          v-for="part in parts"
          :key="part.key"
        >
          <b>{{ part.key }}:</b> {{ part.text }}
        </p>
      </div>
    </div>
  </span>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { BlueIcon, useBluePopover } from '@bluerobotics/bluevue'
import type { Help } from '@/help'

const props = defineProps<{
  /** The control's name, for assistive technology. */
  label: string
  help: Help
}>()

const { anchorRef, popoverRef, popoverId, activatorProps, isOpen, isPositioned, floatingStyles, onToggle } =
  useBluePopover({ placement: 'bottom-start' })

const parts = computed(() => [
  { key: 'What', text: props.help.what },
  { key: 'How', text: props.help.how },
  { key: 'When', text: props.help.when },
])
</script>

<style scoped>
.info-hint-button {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  /* 32 px target for a finger, drawn small. */
  min-width: 32px;
  min-height: 32px;
  color: white;
  opacity: 0.6;
  cursor: pointer;
}
.info-hint-button:hover,
.info-hint-button:focus-visible,
.info-hint-button[aria-expanded='true'] {
  opacity: 1;
}
.info-hint-card {
  width: min(300px, calc(var(--viewport-width, 100vw) - 32px));
  padding: 8px 10px;
  border-radius: 4px;
  background: #333333f2;
  color: white;
  font-size: 13px;
  line-height: 1.35;
  transition: opacity 150ms;
}
.info-hint-card p + p {
  margin-top: 4px;
}
</style>
