<template>
  <div
    ref="root"
    class="w-full"
  >
    <slot />
    <!-- bluevue draws the label inside its own row with no slot beside it: the (i) is teleported
         in right after that label. -->
    <Teleport
      v-if="host"
      :to="host"
    >
      <InfoHint
        :label="label"
        :help="help"
        class="ml-0 mr-6"
      />
    </Teleport>
  </div>
</template>

<script setup lang="ts">
import { onMounted, onUpdated, ref } from 'vue'
import type { Help } from '@/help'
import InfoHint from './InfoHint.vue'

defineProps<{
  label: string
  help: Help
}>()

const root = ref<HTMLElement | null>(null)
const host = ref<HTMLElement | null>(null)

// The label's cell. It is found again after every update: a control that remounts (a button group
// follows its value by key) takes the old cell with it.
const findHost = () => {
  const cell = root.value?.querySelector('label')?.parentElement ?? null
  if (cell === host.value) return
  if (cell) {
    cell.style.display = 'flex'
    cell.style.alignItems = 'center'
    const label = cell.querySelector('label')
    if (label) label.style.marginRight = '0'
  }
  host.value = cell
}
onMounted(findHost)
onUpdated(findHost)
</script>
