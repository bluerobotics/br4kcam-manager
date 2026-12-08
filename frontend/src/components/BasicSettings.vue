<template>
  <div class="px-6 pt-4 pb-1">
    <div
      v-if="isConfigured === false"
      class="mb-4 rounded-[6px] border border-[#FB8C0055] bg-[#FB8C0022] p-3 text-[#FFB74D]"
    >
      <div class="flex items-center gap-2 text-sm font-medium">
        <BlueIcon
          name="mdi-alert"
          :size="18"
        />
        Hardware setup required
      </div>
      <div class="text-sm mt-1 opacity-90">
        Complete the Hardware setup section below to enable full camera controls.
      </div>
      <div class="mt-3">
        <BlueButton
          density="compact"
          theme="dark"
          @click="scrollToHardwareSetup"
        >
          Go to setup
        </BlueButton>
      </div>
    </div>
    <ProControls
      :selected-camera-uuid="selectedCameraUuid"
      :disabled="isConfigured !== true || cameraControlsDisabled"
      :one-push-awb="onePushAwb"
      @error="emit('error', $event)"
    >
      <template #tilt>
        <HintRow
          label="Stabilize mount"
          :help="HELP.stabilizeMount"
        >
          <BlueTooltip
            text="Disabled while the vehicle is armed"
            :disabled="!vehicleArmed"
            class="block w-full"
          >
            <BlueSwitch
              :key="tiltStabilizationSwitchKey"
              :model-value="tiltStabilizationEnabled"
              :disabled="actuatorControlsDisabled || tiltStabilizationPending || vehicleArmed"
              name="tilt-stabilization"
              label="Stabilize mount"
              theme="dark"
              @update:model-value="requestAutopilotRestart(() => updateTiltStabilization($event as boolean))"
            />
          </BlueTooltip>
        </HintRow>
      </template>
    </ProControls>
    <div
      ref="hardwareSetupPanel"
      class="relative"
    >
      <div
        ref="hardwareSetupHighlight"
        class="absolute inset-0 pointer-events-none opacity-0 z-10 bg-white/20 rounded-lg blur-[1px]"
      />
      <BlueExpansiblePanel
        title="Hardware setup"
        :expanded="panelsOpen.hardware"
        body-class="px-13 pt-4 pb-4"
        theme="dark"
        @update:expanded="panelsOpen.hardware = $event"
      >
        <!-- The group reads preSelected only when mounted, so it remounts to follow the lens -->
        <BlueButtonGroup
          :key="selectedLens"
          label="Lens"
          info-tooltip="The lens fitted to this camera. It sets which servos the setup configures."
          :disabled="hardwareSetupControlsDisabled"
          :button-items="lensButtonItems"
          theme="dark"
          type="switch"
        />
        <div
          v-if="lensChangeNotice"
          class="mb-4 rounded-[6px] border border-[#FB8C0055] bg-[#FB8C0022] p-3 text-sm text-[#FFB74D]"
        >
          {{ lensChangeNotice }}
        </div>
        <div>
          <p class="mb-3">
            Assign Navigator PWM output channels to your camera functions below. The recommended setup is:
          </p>
          <p class="mb-3">
            Mount tilt limits can also be configured in
            <a
              :href="blueosCameraSetupUrl"
              target="_blank"
              rel="noopener"
              class="underline"
            >BlueOS camera setup</a>.
          </p>
          <ul class="list-disc pl-5 mb-4 text-base">
            <template v-if="!selectedLensIsFixedFocus">
              <li><b>Focus</b>: Connect the camera's Focus cable to Navigator's <b>PWM Channel 10</b></li>
              <li><b>Zoom</b>: Connect the camera's Zoom cable to Navigator's <b>PWM Channel 11</b></li>
              <li><b>Script</b>: Navigator's <b>PWM Channel 12</b> is used as an <i>input</i> used by the internal Lua script that enables Focus/Zoom correlation (no physical cable connects here)</li>
            </template>
            <li><b>Tilt</b>: Connect the camera's Tilt cable to Navigator's <b>PWM Channel 16</b></li>
          </ul>
          <p
            v-if="selectedLensIsFixedFocus"
            class="mb-3"
          >
            A fixed-focus lens has no focus or zoom servo, so only tilt is set up and no autopilot script is needed.
          </p>
          <p class="mb-3">
            Click <b>Apply default hardware setup</b> to use the recommended configuration above, or click <b>Advanced setup</b> to customize your channel assignments and parameters.
          </p>
        </div>

        <!-- Default Simple Setup -->
        <div
          v-if="!showAdvancedHardware"
          class="px-3 pt-3"
        >
          <p
            v-if="hardwareSetupDisabledReason"
            class="text-sm opacity-80 mb-3 text-right"
          >
            {{ hardwareSetupDisabledReason }}
          </p>
          <p
            v-if="setupPreviewError"
            class="text-sm text-[#FF8A80] mb-3 text-right"
          >
            {{ setupPreviewError }}
          </p>
          <div class="flex flex-row gap-3 mt-5 justify-end">
            <BlueTooltip
              text="Choose the PWM channels and limits yourself"
              theme="dark"
            >
              <BlueButton
                :disabled="hardwareSetupControlsDisabled"
                density="compact"
                theme="dark"
                @click="showAdvancedHardware = true"
              >
                Advanced setup
              </BlueButton>
            </BlueTooltip>
            <BlueTooltip
              :text="vehicleArmed ? 'Disabled while the vehicle is armed' : 'Set up the lens, channels and script as recommended'"
            >
              <BlueButton
                variant="filled"
                density="compact"
                :disabled="hardwareSetupControlsDisabled || vehicleArmed"
                :loading="props.loading"
                theme="dark"
                @click="resetToRecommendedDefaults(false)"
              >
                Apply default hardware setup
              </BlueButton>
            </BlueTooltip>
          </div>
        </div>

        <!-- Advanced Setup -->
        <div v-else>
          <!-- Focus, Zoom and Script Groups: a fixed-focus lens has none of them -->
          <template v-if="!selectedLensIsFixedFocus">
            <!-- Focus Group -->
            <BlueExpansiblePanel
              title="Focus"
              expanded
              body-class="px-13 pt-4 pb-4"
              theme="dark"
            >
              <BlueSelect
                v-model="intendedFocusAndZoomParams.focus_channel"
                info-tooltip="Navigator PWM output channel wired to the focus servo."
                :disabled="hardwareSetupControlsDisabled"
                label="PWM Output Channel"
                :items="availableServoChannelOptions"
                :error-messages="channelErrors.focus_channel ? [channelErrors.focus_channel] : []"
                theme="dark"
                @update:model-value="handleChannelChanges('focus_channel', $event)"
              />
              <div class="flex flex-row gap-3">
                <label class="flex min-w-0 flex-1 flex-col gap-1 text-xs opacity-70">
                  Min (µs)
                  <BlueInput
                    v-model="focusChannelMin"
                    info-tooltip="The minimum PWM pulse width for the focus servo, in µs."
                    name="focus-channel-min"
                    :disabled="hardwareSetupControlsDisabled"
                    type="number"
                    width="100%"
                    theme="dark"
                  />
                </label>
                <label class="flex min-w-0 flex-1 flex-col gap-1 text-xs opacity-70">
                  Trim (µs)
                  <BlueInput
                    v-model="focusChannelTrim"
                    info-tooltip="The centre (trim) PWM pulse width for the focus servo, in µs."
                    name="focus-channel-trim"
                    :disabled="hardwareSetupControlsDisabled"
                    type="number"
                    width="100%"
                    theme="dark"
                  />
                </label>
                <label class="flex min-w-0 flex-1 flex-col gap-1 text-xs opacity-70">
                  Max (µs)
                  <BlueInput
                    v-model="focusChannelMax"
                    info-tooltip="The maximum PWM pulse width for the focus servo, in µs."
                    name="focus-channel-max"
                    :disabled="hardwareSetupControlsDisabled"
                    type="number"
                    width="100%"
                    theme="dark"
                  />
                </label>
              </div>
              <label class="flex min-w-0 flex-col gap-1 text-xs opacity-70">
                Focus Margin Gain
                <BlueInput
                  v-model="focusMarginGain"
                  info-tooltip="Focus margin gain used by the focus/zoom correlation script."
                  name="focus-margin-gain"
                  :disabled="hardwareSetupControlsDisabled"
                  type="number"
                  width="100%"
                  theme="dark"
                />
              </label>
              <label class="flex min-w-0 flex-col gap-1 text-xs opacity-70">
                Speed (%/s)
                <BlueInput
                  v-model="focusSpeed"
                  info-tooltip="How fast a continuous focus command (joystick or GCS) moves the focus, in percent of its travel per second, from 0 to 100. Sets CAMn_FOC_RAT_MAX, which needs ArduSub 4.7.3 or newer."
                  name="focus-speed"
                  :disabled="hardwareSetupControlsDisabled"
                  type="number"
                  width="100%"
                  theme="dark"
                />
              </label>
            </BlueExpansiblePanel>

            <!-- Zoom Group -->
            <BlueExpansiblePanel
              title="Zoom"
              expanded
              body-class="px-13 pt-4 pb-4"
              theme="dark"
            >
              <BlueSelect
                v-model="intendedFocusAndZoomParams.zoom_channel"
                info-tooltip="Navigator PWM output channel wired to the zoom servo."
                :disabled="hardwareSetupControlsDisabled"
                label="PWM Output Channel"
                :items="availableServoChannelOptions"
                :error-messages="channelErrors.zoom_channel ? [channelErrors.zoom_channel] : []"
                theme="dark"
                @update:model-value="handleChannelChanges('zoom_channel', $event)"
              />
              <div class="flex flex-row gap-3">
                <label class="flex min-w-0 flex-1 flex-col gap-1 text-xs opacity-70">
                  Min (µs)
                  <BlueInput
                    v-model="zoomChannelMin"
                    info-tooltip="The minimum PWM pulse width for the zoom servo, in µs."
                    name="zoom-channel-min"
                    :disabled="hardwareSetupControlsDisabled"
                    type="number"
                    width="100%"
                    theme="dark"
                  />
                </label>
                <label class="flex min-w-0 flex-1 flex-col gap-1 text-xs opacity-70">
                  Trim (µs)
                  <BlueInput
                    v-model="zoomChannelTrim"
                    info-tooltip="The centre (trim) PWM pulse width for the zoom servo, in µs."
                    name="zoom-channel-trim"
                    :disabled="hardwareSetupControlsDisabled"
                    type="number"
                    width="100%"
                    theme="dark"
                  />
                </label>
                <label class="flex min-w-0 flex-1 flex-col gap-1 text-xs opacity-70">
                  Max (µs)
                  <BlueInput
                    v-model="zoomChannelMax"
                    info-tooltip="The maximum PWM pulse width for the zoom servo, in µs."
                    name="zoom-channel-max"
                    :disabled="hardwareSetupControlsDisabled"
                    type="number"
                    width="100%"
                    theme="dark"
                  />
                </label>
              </div>
              <label class="flex min-w-0 flex-col gap-1 text-xs opacity-70">
                Speed (%/s)
                <BlueInput
                  v-model="zoomSpeed"
                  info-tooltip="How fast a continuous zoom command (joystick or GCS) moves the zoom, in percent of its travel per second, from 0 to 100. Sets CAMn_ZOM_RAT_MAX, which needs ArduSub 4.7.3 or newer."
                  name="zoom-speed"
                  :disabled="hardwareSetupControlsDisabled"
                  type="number"
                  width="100%"
                  theme="dark"
                />
              </label>
            </BlueExpansiblePanel>

            <!-- Script Group -->
            <BlueExpansiblePanel
              title="Script"
              expanded
              body-class="px-13 pt-4 pb-4"
              theme="dark"
            >
              <BlueSelect
                v-model="intendedFocusAndZoomParams.script_channel"
                info-tooltip="Navigator PWM input channel read by the focus/zoom correlation script."
                :disabled="hardwareSetupControlsDisabled"
                label="PWM Input Channel"
                :items="availableServoChannelOptions"
                :error-messages="channelErrors.script_channel ? [channelErrors.script_channel] : []"
                theme="dark"
                @update:model-value="handleChannelChanges('script_channel', $event)"
              />
              <div class="flex flex-row gap-3">
                <label class="flex min-w-0 flex-1 flex-col gap-1 text-xs opacity-70">
                  Min (µs)
                  <BlueInput
                    v-model="scriptChannelMin"
                    info-tooltip="The minimum PWM pulse width of the script channel, in µs."
                    name="script-channel-min"
                    :disabled="hardwareSetupControlsDisabled"
                    type="number"
                    width="100%"
                    theme="dark"
                  />
                </label>
                <label class="flex min-w-0 flex-1 flex-col gap-1 text-xs opacity-70">
                  Trim (µs)
                  <BlueInput
                    v-model="scriptChannelTrim"
                    info-tooltip="The centre (trim) PWM pulse width of the script channel, in µs."
                    name="script-channel-trim"
                    :disabled="hardwareSetupControlsDisabled"
                    type="number"
                    width="100%"
                    theme="dark"
                  />
                </label>
                <label class="flex min-w-0 flex-1 flex-col gap-1 text-xs opacity-70">
                  Max (µs)
                  <BlueInput
                    v-model="scriptChannelMax"
                    info-tooltip="The maximum PWM pulse width of the script channel, in µs."
                    name="script-channel-max"
                    :disabled="hardwareSetupControlsDisabled"
                    type="number"
                    width="100%"
                    theme="dark"
                  />
                </label>
              </div>
              <div class="flex flex-col gap-[15px]">
                <BlueSelect
                  v-model="intendedFocusAndZoomParams.camera_id"
                  info-tooltip="The camera this setup applies to. Fixed."
                  :disabled="props.disabled || true"
                  label="Camera ID"
                  :items="cameraIdOptions"
                  theme="dark"
                />
                <BlueSwitch
                  v-model="intendedFocusAndZoomParams.enable_focus_and_zoom_correlation"
                  info-tooltip="Keeps the focus matched to the zoom while you zoom."
                  :disabled="hardwareSetupControlsDisabled"
                  name="focus-zoom-correlation"
                  label="Focus/Zoom Correlation"
                  theme="dark"
                />
              </div>
            </BlueExpansiblePanel>
          </template>

          <!-- Tilt Group -->
          <BlueExpansiblePanel
            title="Tilt"
            expanded
            body-class="px-13 pt-4 pb-4"
            theme="dark"
          >
            <BlueSelect
              v-model="intendedFocusAndZoomParams.tilt_channel"
              info-tooltip="Navigator PWM output channel wired to the tilt servo."
              :disabled="hardwareSetupControlsDisabled"
              label="PWM Output Channel"
              :items="availableServoChannelOptions"
              :error-messages="channelErrors.tilt_channel ? [channelErrors.tilt_channel] : []"
              theme="dark"
              @update:model-value="handleChannelChanges('tilt_channel', $event)"
            />
            <div class="flex flex-row gap-3">
              <label class="flex min-w-0 flex-1 flex-col gap-1 text-xs opacity-70">
                Min (µs)
                <BlueInput
                  v-model="tiltChannelMin"
                  info-tooltip="The minimum PWM pulse width for the tilt servo, in µs."
                  name="tilt-channel-min"
                  :disabled="hardwareSetupControlsDisabled"
                  type="number"
                  width="100%"
                  theme="dark"
                />
              </label>
              <label class="flex min-w-0 flex-1 flex-col gap-1 text-xs opacity-70">
                Trim (µs)
                <BlueInput
                  v-model="tiltChannelTrim"
                  info-tooltip="The centre (trim) PWM pulse width for the tilt servo, in µs."
                  name="tilt-channel-trim"
                  :disabled="hardwareSetupControlsDisabled"
                  type="number"
                  width="100%"
                  theme="dark"
                />
              </label>
              <label class="flex min-w-0 flex-1 flex-col gap-1 text-xs opacity-70">
                Max (µs)
                <BlueInput
                  v-model="tiltChannelMax"
                  info-tooltip="The maximum PWM pulse width for the tilt servo, in µs."
                  name="tilt-channel-max"
                  :disabled="hardwareSetupControlsDisabled"
                  type="number"
                  width="100%"
                  theme="dark"
                />
              </label>
            </div>
            <div class="flex flex-row gap-3">
              <label class="flex min-w-0 flex-1 flex-col gap-1 text-xs opacity-70">
                Pitch Min (°)
                <BlueInput
                  v-model="tiltMntPitchMin"
                  info-tooltip="The lowest mount pitch, in degrees."
                  name="tilt-mnt-pitch-min"
                  :disabled="hardwareSetupControlsDisabled"
                  type="number"
                  width="100%"
                  theme="dark"
                />
              </label>
              <label class="flex min-w-0 flex-1 flex-col gap-1 text-xs opacity-70">
                Pitch Max (°)
                <BlueInput
                  v-model="tiltMntPitchMax"
                  info-tooltip="The highest mount pitch, in degrees."
                  name="tilt-mnt-pitch-max"
                  :disabled="hardwareSetupControlsDisabled"
                  type="number"
                  width="100%"
                  theme="dark"
                />
              </label>
            </div>
            <div class="flex flex-col gap-[15px]">
              <BlueSwitch
                v-model="intendedFocusAndZoomParams.tilt_channel_reversed"
                info-tooltip="Reverses the tilt direction."
                :disabled="hardwareSetupControlsDisabled"
                name="tilt-channel-reversed"
                label="Reverse Direction"
                theme="dark"
              />
              <BlueSelect
                v-model="intendedFocusAndZoomParams.tilt_mnt_type"
                info-tooltip="The type of tilt mount: servo or brushless PWM."
                :disabled="hardwareSetupControlsDisabled"
                label="Mount Type"
                :items="mountTypeOptions"
                theme="dark"
              />
            </div>
          </BlueExpansiblePanel>

          <!-- Action Buttons -->
          <div class="flex flex-col items-end gap-3 mt-5">
            <p
              v-if="hardwareSetupDisabledReason"
              class="text-sm opacity-80 mb-0"
            >
              {{ hardwareSetupDisabledReason }}
            </p>
            <p
              v-if="setupPreviewError"
              class="text-sm text-[#FF8A80] mb-0"
            >
              {{ setupPreviewError }}
            </p>
            <div class="flex flex-row gap-3 justify-end">
              <BlueTooltip
                text="Go back to the recommended setup"
                theme="dark"
              >
                <BlueButton
                  :disabled="hardwareSetupControlsDisabled"
                  density="compact"
                  theme="dark"
                  @click="showAdvancedHardware = false"
                >
                  Back to simple
                </BlueButton>
              </BlueTooltip>
              <BlueTooltip
                :text="vehicleArmed ? 'Disabled while the vehicle is armed' : 'Save your channel setup to the autopilot'"
              >
                <BlueButton
                  variant="filled"
                  density="compact"
                  :disabled="hasChannelErrors || hardwareSetupControlsDisabled || vehicleArmed"
                  :loading="props.loading"
                  theme="dark"
                  @click="requestCustomHardwareSetup"
                >
                  Apply custom hardware setup
                </BlueButton>
              </BlueTooltip>
            </div>
          </div>
        </div>
      </BlueExpansiblePanel>
    </div>
  </div>

  <AutopilotRestartDialog
    :show="pendingAutopilotRestart !== null"
    :preview="pendingRestartPreview"
    @cancel="closeAutopilotRestart"
    @confirm="confirmAutopilotRestart"
  />

  <WelcomeDialog
    :show="showWelcomeOverlay"
    @close="showWelcomeDialog = false"
    @go-to-setup="onWelcomeGoToSetup"
  />
</template>

<script setup lang="ts">
import { computed, nextTick, ref, toRef, watch } from 'vue'
import {
  BlueButton,
  BlueButtonGroup,
  BlueExpansiblePanel,
  BlueIcon,
  BlueInput,
  BlueSwitch,
  BlueTooltip,
} from '@bluerobotics/bluevue'
import BlueSelect from '@/components/common/BlueSelect.vue'
import { backendClient } from '@/utils/backendClient'
import { rebootCamera } from '@/utils/rebootCamera'
import { useCameraState } from '@/utils/useCameraState'
import type { ActuatorsConfig, ActuatorsControl, ActuatorsParametersConfig, CameraID, LensType, MountType, ServoChannel, SetupPreview } from '@/bindings/autopilot'
import type { CameraStateEvent, OnePushAwbStatus } from '@/bindings/br4kcam_api'
import HintRow from '@/components/HintRow.vue'
import ProControls from '@/components/ProControls.vue'
import { HELP } from '@/help'
import WelcomeDialog from './WelcomeDialog.vue'
import AutopilotRestartDialog from './AutopilotRestartDialog.vue'
import {
  autopilotDependentControlsBlocked,
  useSystemHealth,
} from '@/utils/useSystemHealth'


const props = defineProps<{
  selectedCameraUuid: string | null
  disabled: boolean
  cameraControlsDisabled: boolean
  loading: boolean
  cockpitMode: boolean
  onePushAwb?: OnePushAwbStatus | null
  backendConnected: boolean
  welcomeOverlayUnblocked: boolean
}>()

const emit = defineEmits<{
  (event: 'error', message: string): void
}>()

const { autopilotState, systemHealth } = useSystemHealth()

interface ServoChannelOption {
  name: string
  value: ServoChannel
}

const servoChannelOptions: ServoChannelOption[] = Array.from({ length: 16 }, (_, i) => ({
  name: `Channel ${i + 1}`,
  value: `SERVO${i + 1}` as ServoChannel,
}))

const currentFocusAndZoomParams = ref<ActuatorsParametersConfig>({
  lens: null,
  camera_id: null,
  zoom_speed: null,
  focus_speed: null,
  focus_channel: null,
  focus_channel_min: null,
  focus_channel_trim: null,
  focus_channel_max: null,
  focus_margin_gain: null,
  script_function: null,
  script_channel: null,
  script_channel_min: null,
  script_channel_trim: null,
  script_channel_max: null,
  enable_focus_and_zoom_correlation: null,
  zoom_channel: null,
  zoom_channel_min: null,
  zoom_channel_trim: null,
  zoom_channel_max: null,
  tilt_channel: null,
  tilt_channel_min: null,
  tilt_channel_trim: null,
  tilt_channel_max: null,
  tilt_channel_reversed: null,
  tilt_mnt_type: null,
  tilt_mnt_pitch_min: null,
  tilt_mnt_pitch_max: null,
})

/** Bumped on camera switch so in-flight actuator POSTs ignore stale `.finally` cleanup. */
const actuatorsRequestGeneration = ref(0)
const isConfigured = ref<boolean | null>(null)
/** Sticky expand state — set once when configuration is first known, never flapped by connectivity. */
const panelsOpen = ref({
  image: true,
  actuators: true,
  actuatorsMore: true,
  video: true,
  hardware: false,
})

/**
 * Setup-first while unconfigured, day-to-day panels once configured.
 *
 * Cockpit runs in a short iframe, so the video panel stays collapsed there.
 */
const applyPanelLayout = (configured: boolean): void => {
  panelsOpen.value = {
    image: configured,
    actuators: configured,
    actuatorsMore: configured && !props.cockpitMode,
    video: configured && !props.cockpitMode,
    hardware: !configured,
  }
}

watch(isConfigured, (value, previous) => {
  if (previous !== null || value === null) return
  applyPanelLayout(value === true)
})

const autopilotBlocksControls = computed(() =>
  autopilotDependentControlsBlocked(systemHealth.value?.autopilot),
)

const hardwareSetupControlsDisabled = computed(
  () => props.disabled || autopilotBlocksControls.value,
)
const hardwareSetupDisabledReason = computed(() => {
  if (!hardwareSetupControlsDisabled.value) return null
  if (!props.backendConnected) return 'Connect to the backend to apply hardware setup.'
  if (autopilotState.value === 'syncing') {
    return 'Waiting for the autopilot to finish syncing parameters…'
  }
  if (autopilotState.value !== 'online') {
    return 'Autopilot must be online to apply hardware setup.'
  }
  return null
})
const showWelcomeDialog = ref<boolean>(true)
const showWelcomeOverlay = computed(
  () =>
    props.welcomeOverlayUnblocked
    && isConfigured.value === false
    && showWelcomeDialog.value
    && autopilotState.value !== 'syncing',
)
const hardwareSetupPanel = ref<HTMLElement | null>(null)
const hardwareSetupHighlight = ref<HTMLElement | null>(null)

const scrollToHardwareSetup = async (): Promise<void> => {
  panelsOpen.value = { ...panelsOpen.value, hardware: true }
  await nextTick()
  hardwareSetupPanel.value?.scrollIntoView({ behavior: 'smooth', block: 'start' })
  hardwareSetupHighlight.value?.animate(
    [{ opacity: 0 }, { opacity: 1, offset: 0.3 }, { opacity: 1, offset: 0.6 }, { opacity: 0 }],
    { duration: 1800 },
  )
}

const onWelcomeGoToSetup = (lens: LensType): void => {
  stagedLens.value = lens
  scrollToHardwareSetup()
  showWelcomeDialog.value = false
}
const showAdvancedHardware = ref(false)

/** Lens picked in Hardware setup or Welcome. Only applying the setup saves it; `null` follows the saved lens. */
const stagedLens = ref<LensType | null>(null)
const savedLens = computed<LensType | null>(() => currentFocusAndZoomParams.value.lens)
/** The lens the next hardware setup apply is for, which decides the setup form. */
const selectedLens = computed<LensType>(() => stagedLens.value ?? savedLens.value ?? 'Motorized')
const selectedLensIsFixedFocus = computed(() => selectedLens.value === 'FixedFocus')

const lensButtonItems = computed(() => [
  {
    name: 'Motorized focus & zoom',
    tooltip: 'The lens has focus and zoom servos',
    preSelected: selectedLens.value === 'Motorized',
    onSelected: () => { stagedLens.value = 'Motorized' },
  },
  {
    name: 'Fixed focus',
    tooltip: 'The lens has no focus or zoom servo',
    preSelected: selectedLens.value === 'FixedFocus',
    onSelected: () => { stagedLens.value = 'FixedFocus' },
  },
])

/** Why the last apply was not offered: a lens change is only applied once its preview shows what it changes. */
const setupPreviewError = ref<string | null>(null)
watch(selectedLens, () => {
  setupPreviewError.value = null
})

/**
 * The fetched `preview`, or `undefined` when a lens change cannot go ahead because its
 * preview failed. Other applies still ask, just without the list.
 */
const checkedSetupPreview = (preview: unknown): SetupPreview | null | undefined => {
  if (isSetupPreview(preview)) return preview
  if (lensChangeNotice.value === null) return null
  setupPreviewError.value = 'Could not load what the lens change would change on the autopilot, so nothing was applied. Wait until the autopilot is connected and its parameters are loaded, then try again.'
  return undefined
}

const lensChangeNotice = computed(() => {
  if (isConfigured.value !== true || savedLens.value == null || selectedLens.value === savedLens.value) {
    return null
  }
  return selectedLensIsFixedFocus.value
    ? 'Applying the setup will release the focus, zoom and script channels this camera used, and remove the autopilot script if no other camera needs it. You will see the exact list before anything is written.'
    : 'Applying the setup will configure the focus, zoom and script channels again and install the autopilot script.'
})
const intendedFocusAndZoomParams = ref<ActuatorsParametersConfig>({
  lens: null,
  camera_id: null,
  zoom_speed: null,
  focus_speed: null,
  focus_channel: null,
  focus_channel_min: null,
  focus_channel_trim: null,
  focus_channel_max: null,
  focus_margin_gain: null,
  script_function: null,
  script_channel: null,
  script_channel_min: null,
  script_channel_trim: null,
  script_channel_max: null,
  enable_focus_and_zoom_correlation: null,
  zoom_channel: null,
  zoom_channel_min: null,
  zoom_channel_trim: null,
  zoom_channel_max: null,
  tilt_channel: null,
  tilt_channel_min: null,
  tilt_channel_trim: null,
  tilt_channel_max: null,
  tilt_channel_reversed: null,
  tilt_mnt_type: null,
  tilt_mnt_pitch_min: null,
  tilt_mnt_pitch_max: null,
})

type NumericParamKey = {
  [K in keyof ActuatorsParametersConfig]: ActuatorsParametersConfig[K] extends number | null ? K : never
}[keyof ActuatorsParametersConfig]

// BlueInput types its emit as widely as its own field allows, so a numeric setting reaches the
// config through a narrowing bridge rather than fifteen inline handlers.
const numberField = (key: NumericParamKey) =>
  computed({
    get: (): number | null => intendedFocusAndZoomParams.value[key],
    set: (value: string | number | null) => {
      const parsed = Number(value)
      intendedFocusAndZoomParams.value[key] = Number.isFinite(parsed) ? parsed : null
    },
  })

const focusChannelMin = numberField('focus_channel_min')
const focusChannelTrim = numberField('focus_channel_trim')
const focusChannelMax = numberField('focus_channel_max')
const focusMarginGain = numberField('focus_margin_gain')
const focusSpeed = numberField('focus_speed')
const zoomSpeed = numberField('zoom_speed')
const zoomChannelMin = numberField('zoom_channel_min')
const zoomChannelTrim = numberField('zoom_channel_trim')
const zoomChannelMax = numberField('zoom_channel_max')
const scriptChannelMin = numberField('script_channel_min')
const scriptChannelTrim = numberField('script_channel_trim')
const scriptChannelMax = numberField('script_channel_max')
const tiltChannelMin = numberField('tilt_channel_min')
const tiltChannelTrim = numberField('tilt_channel_trim')
const tiltChannelMax = numberField('tilt_channel_max')
const tiltMntPitchMin = numberField('tilt_mnt_pitch_min')
const tiltMntPitchMax = numberField('tilt_mnt_pitch_max')

const defaultFocusAndZoomParams = ref<ActuatorsParametersConfig>({
  lens: null,
  camera_id: null,
  zoom_speed: null,
  focus_speed: null,
  focus_channel: null,
  focus_channel_min: null,
  focus_channel_trim: null,
  focus_channel_max: null,
  focus_margin_gain: null,
  script_function: null,
  script_channel: null,
  script_channel_min: null,
  script_channel_trim: null,
  script_channel_max: null,
  enable_focus_and_zoom_correlation: null,
  zoom_channel: null,
  zoom_channel_min: null,
  zoom_channel_trim: null,
  zoom_channel_max: null,
  tilt_channel: null,
  tilt_channel_min: null,
  tilt_channel_trim: null,
  tilt_channel_max: null,
  tilt_channel_reversed: null,
  tilt_mnt_type: null,
  tilt_mnt_pitch_min: null,
  tilt_mnt_pitch_max: null,
})

watch(
  () => props.selectedCameraUuid,
  () => {
    actuatorsRequestGeneration.value += 1
    isConfigured.value = null
    showAdvancedHardware.value = false
    stagedLens.value = null
    setupPreviewError.value = null
    // A pending confirmation was for the previous camera.
    pendingAutopilotRestart.value = null
    pendingRestartPreview.value = null
    const emptyParams: ActuatorsParametersConfig = {
      lens: null,
      camera_id: null,
      zoom_speed: null,
      focus_speed: null,
      focus_channel: null,
      focus_channel_min: null,
      focus_channel_trim: null,
      focus_channel_max: null,
      focus_margin_gain: null,
      script_function: null,
      script_channel: null,
      script_channel_min: null,
      script_channel_trim: null,
      script_channel_max: null,
      enable_focus_and_zoom_correlation: null,
      zoom_channel: null,
      zoom_channel_min: null,
      zoom_channel_trim: null,
      zoom_channel_max: null,
      tilt_channel: null,
      tilt_channel_min: null,
      tilt_channel_trim: null,
      tilt_channel_max: null,
      tilt_channel_reversed: null,
      tilt_mnt_type: null,
      tilt_mnt_pitch_min: null,
      tilt_mnt_pitch_max: null,
    }
    intendedFocusAndZoomParams.value = { ...emptyParams }
    currentFocusAndZoomParams.value = { ...emptyParams }
    defaultFocusAndZoomParams.value = { ...emptyParams }
  },
)

const CHANNEL_KEYS = ['focus_channel', 'zoom_channel', 'tilt_channel', 'script_channel'] as const
type ChannelKey = (typeof CHANNEL_KEYS)[number]

/** Channels the selected lens uses: a fixed-focus lens only has tilt. */
const activeChannelKeys = computed<readonly ChannelKey[]>(() =>
  selectedLensIsFixedFocus.value ? ['tilt_channel'] : CHANNEL_KEYS,
)

const channelErrors = computed(() => {
  const errors: Record<ChannelKey, string | null> = {
    focus_channel: null,
    zoom_channel: null,
    tilt_channel: null,
    script_channel: null,
  }

  const channels = activeChannelKeys.value

  // Check required
  for (const key of channels) {
    if (intendedFocusAndZoomParams.value[key] == null) {
      errors[key] = 'Required'
    }
  }

  // Check duplicates (only if all are selected)
  const selected = channels.map(k => intendedFocusAndZoomParams.value[k]).filter(c => c !== null)
  if (new Set(selected).size !== selected.length) {
    // Mark duplicates
    const seen = new Set<ServoChannel>()
    for (const key of channels) {
      const val = intendedFocusAndZoomParams.value[key]
      if (val === null) continue
      if (seen.has(val)) {
        errors[key] = 'Duplicate channel'
      } else {
        seen.add(val)
      }
    }
  }

  return errors
})

const hasChannelErrors = computed(() => 
  Object.values(channelErrors.value).some(err => err !== null)
)

const cameraIdOptions = [
  { name: 'CAM1', value: 'CAM1' },
  { name: 'CAM2', value: 'CAM2' },
] satisfies { name: string; value: CameraID }[];

const mountTypeOptions = [
  { name: 'Servo', value: 'Servo' },
  { name: 'Brushless PWM', value: 'BrushlessPWM' },
] satisfies { name: string; value: MountType }[];

const blueosCameraSetupUrl = `${window.location.origin}/vehicle/setup/configure/camera`

const applyConfigParameters = (newParams: ActuatorsParametersConfig): void => {
  currentFocusAndZoomParams.value = { ...newParams }
}

const applyActuatorsConfig = (data: ActuatorsConfig) => {
  const newParams = data?.parameters
  if (newParams) {
    if (intendedFocusAndZoomParams.value.camera_id === null) {
      intendedFocusAndZoomParams.value = { ...newParams }
    }
    applyConfigParameters(newParams)
  } else {
    console.warn("Received null 'parameters' from response:", data)
  }
}

const applyActuatorsDefaultConfig = (data: ActuatorsConfig) => {
  const newParams = data?.parameters
  if (newParams) {
    defaultFocusAndZoomParams.value = { ...newParams }
    if (intendedFocusAndZoomParams.value.camera_id === null) {
      intendedFocusAndZoomParams.value = { ...newParams }
    }
  }
}

const applyCameraStateEvent = (body: unknown) => {
  if (!props.selectedCameraUuid) return
  if (typeof body !== 'object' || body === null) return

  const data = body as CameraStateEvent
  if (data.camera_uuid !== props.selectedCameraUuid) return

  if (data.actuators_config) {
    applyActuatorsConfig(data.actuators_config as ActuatorsConfig)
  }
  if (data.actuators_default_config) {
    applyActuatorsDefaultConfig(data.actuators_default_config as ActuatorsConfig)
  }
  if (typeof data.actuators_configured === 'boolean') {
    isConfigured.value = data.actuators_configured
  }
}

useCameraState(toRef(props, 'selectedCameraUuid'), applyCameraStateEvent)

const isHardwareSetupComplete = computed<boolean>(() =>
  activeChannelKeys.value.every((key) => intendedFocusAndZoomParams.value[key] !== null),
)

const availableServoChannelOptions = computed(() => {
  const activeChannels = activeChannelKeys.value.map((key) => intendedFocusAndZoomParams.value[key])
  const selectedChannels = new Set(activeChannels.filter(channel => channel !== null))

  return servoChannelOptions.map(option => ({
    ...option,
    disabled: selectedChannels.has(option.value) && !activeChannels.includes(option.value),
  }))
})

// Same convention as BlueOS "Stabilize mount": Servo mount type is stabilized, BrushlessPWM is not.
const tiltStabilizationEnabled = computed(
  () => currentFocusAndZoomParams.value.tilt_mnt_type === 'Servo',
)
const tiltStabilizationPending = ref(false)
const actuatorControlsDisabled = computed(
  () => isConfigured.value !== true || props.disabled || autopilotBlocksControls.value,
)
const vehicleArmed = computed(() => systemHealth.value?.vehicle_armed === true)
// A UI action that may restart the autopilot waits here until the user confirms.
const pendingAutopilotRestart = ref<(() => void) | null>(null)
/** What the pending hardware setup apply changes, shown with the confirmation. */
const pendingRestartPreview = ref<SetupPreview | null>(null)
// BlueSwitch flips its own state on click and only resyncs when its model prop changes, so
// closing the dialog remounts the switch to show the real value again.
const tiltStabilizationSwitchKey = ref(0)

const updateTiltStabilization = (enabled: boolean): void => {
  if (!props.selectedCameraUuid || props.disabled || tiltStabilizationPending.value || vehicleArmed.value) return

  const cameraUuid = props.selectedCameraUuid
  const generation = actuatorsRequestGeneration.value
  const previous = currentFocusAndZoomParams.value.tilt_mnt_type
  const mountType: MountType = enabled ? 'Servo' : 'BrushlessPWM'
  currentFocusAndZoomParams.value = { ...currentFocusAndZoomParams.value, tilt_mnt_type: mountType }
  tiltStabilizationPending.value = true

  const payload: ActuatorsControl = {
    camera_uuid: cameraUuid,
    action: 'setActuatorsConfig',
    json: { parameters: { tilt_mnt_type: mountType } as ActuatorsParametersConfig } as ActuatorsConfig,
  }

  backendClient
    .request('POST', '/autopilot/control', payload)
    .then((data) => {
      if (
        props.selectedCameraUuid !== cameraUuid ||
        generation !== actuatorsRequestGeneration.value
      ) {
        return
      }
      const newParams = (data as ActuatorsConfig)?.parameters
      if (newParams) {
        applyConfigParameters(newParams)
      }
    })
    .catch((error) => {
      if (
        props.selectedCameraUuid !== cameraUuid ||
        generation !== actuatorsRequestGeneration.value
      ) {
        return
      }
      currentFocusAndZoomParams.value = { ...currentFocusAndZoomParams.value, tilt_mnt_type: previous }
      console.log('Error sending tilt_mnt_type control', error.message)
    })
    .finally(() => {
      if (generation === actuatorsRequestGeneration.value) {
        tiltStabilizationPending.value = false
      }
    })
}

const requestAutopilotRestart = (run: () => void, preview: SetupPreview | null = null): void => {
  if (vehicleArmed.value) return
  pendingRestartPreview.value = preview
  pendingAutopilotRestart.value = run
}

const closeAutopilotRestart = (): void => {
  pendingAutopilotRestart.value = null
  pendingRestartPreview.value = null
  tiltStabilizationSwitchKey.value += 1
}

const isSetupPreview = (value: unknown): value is SetupPreview =>
  typeof value === 'object'
  && value !== null
  && Array.isArray((value as SetupPreview).changes)
  && Array.isArray((value as SetupPreview).released)

const confirmAutopilotRestart = (): void => {
  const run = pendingAutopilotRestart.value
  closeAutopilotRestart()
  if (run && !vehicleArmed.value) run()
}

// eslint-disable-next-line @typescript-eslint/no-explicit-any
const handleChannelChanges = (param: keyof ActuatorsParametersConfig, value: any): void => {
  if (!props.selectedCameraUuid || props.disabled) return

  // Optional: prevent duplicates (though UI should disable them)
  const isAlreadySelected = activeChannelKeys.value.some(
    (key) => key !== param && intendedFocusAndZoomParams.value[key] === value
  )

  if (isAlreadySelected && value !== null) {
    console.warn(`Channel ${value} is already in use`)
    return
  }

  intendedFocusAndZoomParams.value[param] = value
}

const doRestart = (cameraUuid?: string) => {
  const uuid = cameraUuid ?? props.selectedCameraUuid
  if (!uuid) {
    return
  }
  // Explicit captured UUID must still reboot even if the current selection is disabled.
  if (cameraUuid == null && props.disabled) {
    return
  }

  rebootCamera(uuid)
    .then((data) => {
      console.log("Got an answer from the restarting request", data)
    })
    .catch((error) => {
      console.error('Failed to reboot camera', error)
    })
}

const updateLuaScript = (): void => {
  if (!props.selectedCameraUuid || props.disabled) return

  backendClient
    .request('POST', '/autopilot/control', {
      camera_uuid: props.selectedCameraUuid,
      action: 'exportLuaScript',
    })
    .then((data) => {
      console.log('Lua script download initiated:', data)
    })
    .catch((error) => {
      console.error('Failed to update Lua script', error)
    })
}

const applyRecommendedCameraSettings = (): void => {
  if (!props.selectedCameraUuid || props.disabled) return

  const payload = {
    camera_uuid: props.selectedCameraUuid,
    action: 'setRecommendedCameraSettings',
  }

  backendClient
    .request('POST', '/camera/control', payload)
    .then((data) => {
      console.log('Recommended camera settings applied:', data)
    })
    .catch((error) => {
      console.error('Failed to apply recommended camera settings', error)
    })
}

/**
 * The custom hardware setup the form describes. The lens is only sent once known, so a
 * setup sent before the saved one loads keeps the saved lens.
 */
const customSetupParameters = (): ActuatorsParametersConfig => ({
  ...(showAdvancedHardware.value ? intendedFocusAndZoomParams.value : defaultFocusAndZoomParams.value),
  lens: stagedLens.value ?? savedLens.value,
})

/** Ask before applying the custom setup, listing what it changes and releases. */
const requestCustomHardwareSetup = async (): Promise<void> => {
  if (!props.selectedCameraUuid || props.disabled || vehicleArmed.value) return
  if (!defaultFocusAndZoomParams.value.camera_id || !intendedFocusAndZoomParams.value) return
  if (!isHardwareSetupComplete.value) {
    console.error('All channel selections are required')
    return
  }
  const cameraUuid = props.selectedCameraUuid
  // What is previewed is exactly what the confirmation applies.
  const parameters = customSetupParameters()
  setupPreviewError.value = null
  const preview = await backendClient
    .request('POST', '/autopilot/control', {
      camera_uuid: cameraUuid,
      action: 'previewSetActuatorsConfig',
      json: { parameters } as ActuatorsConfig,
    })
    .catch(() => null)
  if (props.selectedCameraUuid !== cameraUuid) return
  const setupPreview = checkedSetupPreview(preview)
  if (setupPreview === undefined) return
  requestAutopilotRestart(() => saveHardwareSetup(cameraUuid, parameters), setupPreview)
}

const saveHardwareSetup = async (cameraUuid: string, parameters: ActuatorsParametersConfig): Promise<void> => {
  if (props.selectedCameraUuid !== cameraUuid || props.disabled) return

  const payload: ActuatorsControl = {
    camera_uuid: cameraUuid,
    action: "setActuatorsConfig",
    json: { parameters } as ActuatorsConfig
  }

  console.log('Saving hardware setup:', payload)

  const generation = actuatorsRequestGeneration.value

  backendClient
    .request('POST', '/autopilot/control', payload)
    .then((data) => {
      if (
        props.selectedCameraUuid !== cameraUuid ||
        generation !== actuatorsRequestGeneration.value
      ) {
        return
      }
      console.log("Got an answer from the setActuatorsConfig request", data)

      const newParams = (data as ActuatorsConfig)?.parameters
      if (newParams) {
        applyConfigParameters(newParams)
        intendedFocusAndZoomParams.value = { ...newParams }
      }
      stagedLens.value = null
      showAdvancedHardware.value = false
      applyPanelLayout(true)
    })
    .catch((error) => {
      const message = 'Error saving hardware setup'
      console.log(message, error.message)
    })
}

/** `force` re-applies every default even when the saved setup already matches them. */
const resetToRecommendedDefaults = async (force: boolean): Promise<void> => {
  if (!props.selectedCameraUuid || props.disabled || vehicleArmed.value) return
  const cameraUuid = props.selectedCameraUuid
  // Only a lens picked here is sent; otherwise the backend keeps the saved one, which may not
  // have loaded here yet.
  const lens = stagedLens.value
  setupPreviewError.value = null
  const preview = await backendClient
    .request('POST', '/autopilot/control', {
      camera_uuid: cameraUuid,
      action: 'previewDefaultSetup',
      json: lens,
    })
    .catch(() => null)
  if (props.selectedCameraUuid !== cameraUuid) return
  const setupPreview = checkedSetupPreview(preview)
  if (setupPreview === undefined) return
  // Only a non-forced apply that changes something reboots the autopilot, so only that one asks first.
  if (!force && setupPreview && setupPreview.changes.length === 0 && setupPreview.released.length === 0) {
    applyRecommendedDefaults(cameraUuid, false, lens)
    return
  }
  requestAutopilotRestart(() => {
    applyRecommendedDefaults(cameraUuid, force, lens)
  }, setupPreview)
}

const applyRecommendedDefaults = async (cameraUuid: string, force: boolean, lens: LensType | null): Promise<void> => {
  if (props.selectedCameraUuid !== cameraUuid || props.disabled) return

  const generation = actuatorsRequestGeneration.value
  const payload = {
    camera_uuid: cameraUuid,
    action: force ? 'forceResetActuatorsConfig' : 'resetActuatorsConfig',
    json: lens,
  }

  backendClient
    .request('POST', '/autopilot/control', payload)
    .then((data) => {
      if (
        props.selectedCameraUuid !== cameraUuid ||
        generation !== actuatorsRequestGeneration.value
      ) {
        return
      }
      console.log("Got an answer from the setActuatorsConfig request", data)

      const newParams = (data as ActuatorsConfig)?.parameters
      if (newParams) {
        applyConfigParameters(newParams)
        intendedFocusAndZoomParams.value = { ...newParams }
      }
      stagedLens.value = null
      showAdvancedHardware.value = false
    })
    .catch((error) => {
      const message = 'Failed to apply default hardware setup'
      console.error(message, error)
    })
}

defineExpose({
  updateLuaScript,
  applyRecommendedCameraSettings,
  rebootCamera: doRestart,
  scrollToHardwareSetup,
  applyPanelLayout,
  resetToRecommendedDefaults,
})

</script>
