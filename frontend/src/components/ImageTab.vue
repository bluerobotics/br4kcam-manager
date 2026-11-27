<template>
  <!-- ImageParameters Sliders -->
  <div class="px-6 pt-5">
    <div class="flex flex-col gap-[15px] px-13">
      <BlueTooltip
        text="Shifts the overall color tint of the image."
        theme="dark"
        class="w-full"
      >
        <BlueSlider
          name="hue"
          label="Hue"
          :model-value="baseParams.hue ?? 0"
          :min="0"
          :max="255"
          :step="1"
          :disabled="props.disabled"
          theme="dark"
          value-weight="regular"
          label-width="130px"
          @update:model-value="updateBaseParameter('hue', $event)"
        />
      </BlueTooltip>
      <BlueTooltip
        text="Makes the whole image lighter or darker."
        theme="dark"
        class="w-full"
      >
        <BlueSlider
          name="brightness"
          label="Brightness"
          :model-value="baseParams.brightness ?? 0"
          :min="0"
          :max="255"
          :step="1"
          :disabled="props.disabled"
          theme="dark"
          value-weight="regular"
          label-width="130px"
          @update:model-value="updateBaseParameter('brightness', $event)"
        />
      </BlueTooltip>
      <BlueTooltip
        text="Sets how strongly edges are sharpened."
        theme="dark"
        class="w-full"
      >
        <BlueSlider
          name="sharpness"
          label="Sharpness"
          :model-value="baseParams.sharpness ?? 0"
          :min="0"
          :max="255"
          :step="1"
          :disabled="props.disabled"
          theme="dark"
          value-weight="regular"
          label-width="130px"
          @update:model-value="updateBaseParameter('sharpness', $event)"
        />
      </BlueTooltip>
      <BlueTooltip
        text="Sets the difference between dark and light areas."
        theme="dark"
        class="w-full"
      >
        <BlueSlider
          name="contrast"
          label="Contrast"
          :model-value="baseParams.contrast ?? 0"
          :min="0"
          :max="255"
          :step="1"
          :disabled="props.disabled"
          theme="dark"
          value-weight="regular"
          label-width="130px"
          @update:model-value="updateBaseParameter('contrast', $event)"
        />
      </BlueTooltip>
      <BlueTooltip
        text="Sets how intense the colors are."
        theme="dark"
        class="w-full"
      >
        <BlueSlider
          name="saturation"
          label="Saturation"
          :model-value="baseParams.saturation ?? 0"
          :min="0"
          :max="255"
          :step="1"
          :disabled="props.disabled"
          theme="dark"
          value-weight="regular"
          label-width="130px"
          @update:model-value="updateBaseParameter('saturation', $event)"
        />
      </BlueTooltip>
      <BlueTooltip
        text="Changes the brightness of the mid-tones."
        theme="dark"
        class="w-full"
      >
        <BlueSlider
          name="gamma"
          label="Gamma"
          :model-value="baseParams.gamma ?? 0"
          :min="0"
          :max="255"
          :step="1"
          :disabled="props.disabled"
          theme="dark"
          value-weight="regular"
          label-width="130px"
          @update:model-value="updateBaseParameter('gamma', $event)"
        />
      </BlueTooltip>
      <BlueTooltip
        text="Brightens dark subjects against a bright background."
        theme="dark"
        class="w-full"
      >
        <BlueSlider
          name="blc_level"
          label="Backlight Compensation"
          :model-value="baseParams.blc_level ?? 0"
          :min="0"
          :max="255"
          :step="1"
          :disabled="props.disabled"
          theme="dark"
          value-weight="regular"
          label-width="130px"
          @update:model-value="updateBaseParameter('blc_level', $event)"
        />
      </BlueTooltip>

      <!-- Restore Image Parameters -->
      <div class="flex justify-end">
        <BlueTooltip
          text="Resets the basic image settings to the camera defaults."
          theme="dark"
        >
          <BlueButton
            theme="dark"
            :loading="processingBaseRestore"
            :disabled="props.disabled || processingBaseRestore"
            @click="doRestoreBase"
          >
            {{ processingBaseRestore ? "Processing..." : "Restore defaults" }}
          </BlueButton>
        </BlueTooltip>
      </div>
    </div>
  </div>

  <div class="mx-6 my-5 border-t border-[#ffffff14]" />

  <div class="px-6">
    <!-- White Balance -->
    <BlueExpansiblePanel
      title="White Balance"
      :expanded="false"
      body-class="px-13 pt-4 pb-4"
      theme="dark"
    >
      <BlueSelect
        :model-value="baseParams.auto_awb"
        :items="autoWhiteBalanceModeOptions"
        label="White Balance Mode"
        info-tooltip="Chooses automatic, manual or temperature-based white balance."
        :disabled="props.disabled || wbBusy"
        theme="dark"
        @update:model-value="updateBaseParameter('auto_awb', $event)"
      />
      <div class="flex justify-end">
        <BlueTooltip
          text="Sets white balance once from the current scene."
          theme="dark"
        >
          <BlueButton
            theme="dark"
            :loading="wbBusy"
            :disabled="props.disabled || wbBusy"
            @click="doWhiteBalance"
          >
            {{ onePushLabel }}
          </BlueButton>
        </BlueTooltip>
      </div>
      <BlueSelect
        v-if="baseParams.auto_awb === BaseAutoWhiteBalanceModeValue.Auto"
        :model-value="baseParams.awb_auto_mode"
        :items="autoWhiteBalanceSceneOptions"
        label="White Balance Scene"
        info-tooltip="Chooses the water color that automatic white balance assumes. Green water is for lakes and coasts. Blue water is for the open sea."
        :disabled="props.disabled || wbBusy"
        theme="dark"
        @update:model-value="updateBaseParameter('awb_auto_mode', $event)"
      />
      <div
        v-if="baseParams.auto_awb === BaseAutoWhiteBalanceModeValue.Manual"
        class="flex flex-col gap-[15px]"
      >
        <BlueTooltip
          text="Sets the red gain used in manual white balance."
          theme="dark"
          class="w-full"
        >
          <BlueSlider
            name="awb_red"
            label="White Balance Red"
            :model-value="baseParams.awb_red ?? 0"
            :min="0"
            :max="255"
            :step="1"
            :disabled="props.disabled || wbBusy"
            theme="dark"
            value-weight="regular"
            label-width="130px"
            @update:model-value="updateBaseParameter('awb_red', $event)"
          />
        </BlueTooltip>
        <BlueTooltip
          text="Sets the green gain used in manual white balance."
          theme="dark"
          class="w-full"
        >
          <BlueSlider
            name="awb_green"
            label="White Balance Green"
            :model-value="baseParams.awb_green ?? 0"
            :min="0"
            :max="255"
            :step="1"
            :disabled="props.disabled || wbBusy"
            theme="dark"
            value-weight="regular"
            label-width="130px"
            @update:model-value="updateBaseParameter('awb_green', $event)"
          />
        </BlueTooltip>
        <BlueTooltip
          text="Sets the blue gain used in manual white balance."
          theme="dark"
          class="w-full"
        >
          <BlueSlider
            name="awb_blue"
            label="White Balance Blue"
            :model-value="baseParams.awb_blue ?? 0"
            :min="0"
            :max="255"
            :step="1"
            :disabled="props.disabled || wbBusy"
            theme="dark"
            value-weight="regular"
            label-width="130px"
            @update:model-value="updateBaseParameter('awb_blue', $event)"
          />
        </BlueTooltip>
      </div>
      <BlueTooltip
        text="Sets the color temperature, in kelvin, used for white balance."
        theme="dark"
        class="w-full"
      >
        <BlueSlider
          v-if="baseParams.auto_awb === BaseAutoWhiteBalanceModeValue.Temperature"
          name="wb_temp"
          label="White Balance Temperature"
          :model-value="baseParams.wb_temp ?? 1500"
          :min="1500"
          :max="15000"
          :step="1"
          :format-display="(kelvin: number) => `${Math.round(kelvin)} K`"
          :disabled="props.disabled || wbBusy"
          theme="dark"
          value-weight="regular"
          label-width="130px"
          @update:model-value="updateBaseParameter('wb_temp', $event)"
        />
      </BlueTooltip>
      <BlueTooltip
        text="Adds a red bias to the white balance result."
        theme="dark"
        class="w-full"
      >
        <BlueSlider
          name="awb_style_red"
          label="White Balance Style Red"
          :model-value="baseParams.awb_style_red ?? 0"
          :min="0"
          :max="255"
          :step="1"
          :disabled="props.disabled || wbBusy"
          theme="dark"
          value-weight="regular"
          label-width="130px"
          @update:model-value="updateBaseParameter('awb_style_red', $event)"
        />
      </BlueTooltip>
      <BlueTooltip
        text="Adds a green bias to the white balance result."
        theme="dark"
        class="w-full"
      >
        <BlueSlider
          name="awb_style_green"
          label="White Balance Style Green"
          :model-value="baseParams.awb_style_green ?? 0"
          :min="0"
          :max="255"
          :step="1"
          :disabled="props.disabled || wbBusy"
          theme="dark"
          value-weight="regular"
          label-width="130px"
          @update:model-value="updateBaseParameter('awb_style_green', $event)"
        />
      </BlueTooltip>
      <BlueTooltip
        text="Adds a blue bias to the white balance result."
        theme="dark"
        class="w-full"
      >
        <BlueSlider
          name="awb_style_blue"
          label="White Balance Style Blue"
          :model-value="baseParams.awb_style_blue ?? 0"
          :min="0"
          :max="255"
          :step="1"
          :disabled="props.disabled || wbBusy"
          theme="dark"
          value-weight="regular"
          label-width="130px"
          @update:model-value="updateBaseParameter('awb_style_blue', $event)"
        />
      </BlueTooltip>
    </BlueExpansiblePanel>
    
    <!-- Exposure/Gain -->
    <BlueExpansiblePanel
      title="Exposure/Gain"
      :expanded="false"
      body-class="px-13 pt-4 pb-4"
      theme="dark"
    >
      <BlueSwitch
        :model-value="advancedParams.low_farme_rate === AdvancedDisplayLowFramerateValue.Open"
        label="Slow Shutter"
        info-tooltip="Lets the camera lower the frame rate to get more light in the dark."
        :disabled="props.disabled"
        name="slow-shutter"
        theme="dark"
        @update:model-value="updateAdvancedParam('low_farme_rate', $event ? AdvancedDisplayLowFramerateValue.Open : AdvancedDisplayLowFramerateValue.Close)"
      />
      <div class="flex flex-col gap-[15px]">
        <BlueTooltip
          text="Sets the highest digital gain that auto gain may use."
          theme="dark"
          class="w-full"
        >
          <BlueSlider
            name="auto_d_gain_max"
            label="Max DGain"
            :model-value="baseParams.auto_DGain_max ?? 0"
            :min="0"
            :max="255"
            :step="1"
            :disabled="props.disabled"
            theme="dark"
            value-weight="regular"
            label-width="130px"
            @update:model-value="updateBaseParameter('auto_DGain_max', $event)"
          />
        </BlueTooltip>
        <BlueTooltip
          text="Sets the highest analog gain that auto gain may use."
          theme="dark"
          class="w-full"
        >
          <BlueSlider
            name="auto_a_gain_max"
            label="Max AGain"
            :model-value="baseParams.auto_AGain_max ?? 0"
            :min="0"
            :max="255"
            :step="1"
            :disabled="props.disabled"
            theme="dark"
            value-weight="regular"
            label-width="130px"
            @update:model-value="updateBaseParameter('auto_AGain_max', $event)"
          />
        </BlueTooltip>
      </div>
      <div class="flex flex-col gap-[15px]">
        <BlueSwitch
          :model-value="baseParams.manual_AGain_enable === BaseManualAGainEnableValue.Open"
          label="Manual AGain"
          info-tooltip="Turns on the fixed analog gain."
          :disabled="props.disabled"
          name="enable-manual-a-gain"
          theme="dark"
          @update:model-value="updateBaseParameter('manual_AGain_enable', $event ? BaseManualAGainEnableValue.Open : BaseManualAGainEnableValue.Close)"
        />
        <BlueTooltip
          text="Sets the fixed analog gain."
          theme="dark"
          class="w-full"
        >
          <BlueSlider
            v-if="baseParams.manual_AGain_enable === BaseManualAGainEnableValue.Open"
            name="manual_a_gain"
            label="Manual AGain Value"
            :model-value="baseParams.manual_AGain ?? 0"
            :min="0"
            :max="255"
            :step="1"
            :disabled="props.disabled"
            theme="dark"
            value-weight="regular"
            label-width="130px"
            @update:model-value="updateBaseParameter('manual_AGain', $event)"
          />
        </BlueTooltip>
        <BlueSwitch
          :model-value="baseParams.manual_DGain_enable === BaseManualDGainEnableValue.Open"
          label="Manual DGain"
          info-tooltip="Turns on the fixed digital gain."
          :disabled="props.disabled"
          name="enable-manual-d-gain"
          theme="dark"
          @update:model-value="updateBaseParameter('manual_DGain_enable', $event ? BaseManualDGainEnableValue.Open : BaseManualDGainEnableValue.Close)"
        />
        <BlueTooltip
          text="Sets the fixed digital gain."
          theme="dark"
          class="w-full"
        >
          <BlueSlider
            v-if="baseParams.manual_DGain_enable === BaseManualDGainEnableValue.Open"
            name="manual_d_gain"
            label="Manual DGain Value"
            :model-value="baseParams.manual_DGain ?? 0"
            :min="0"
            :max="255"
            :step="1"
            :disabled="props.disabled"
            theme="dark"
            value-weight="regular"
            label-width="130px"
            @update:model-value="updateBaseParameter('manual_DGain', $event)"
          />
        </BlueTooltip>
      </div>
      <BlueTooltip
        text="Sets the highest total gain the camera may apply."
        theme="dark"
        class="w-full"
      >
        <BlueSlider
          name="max_sys_gain"
          label="Max SysGain"
          :model-value="baseParams.max_sys_gain ?? 0"
          :min="0"
          :max="255"
          :step="1"
          :disabled="props.disabled"
          theme="dark"
          value-weight="regular"
          label-width="130px"
          @update:model-value="updateBaseParameter('max_sys_gain', $event)"
        />
      </BlueTooltip>

      <BlueSelect
        :model-value="baseParams.AE_strategy_mode"
        :items="autoExposureStrategyModeOptions"
        label="Exposure Strategy"
        info-tooltip="Chooses what automatic exposure favors."
        :disabled="props.disabled"
        theme="dark"
        @update:model-value="updateBaseParameter('AE_strategy_mode', $event)"
      />
      <BlueSelect
        :model-value="baseParams.auto_exposureEx"
        :items="exposureModeOptions"
        label="Exposure Mode"
        info-tooltip="Chooses automatic or manual exposure time."
        :disabled="props.disabled"
        theme="dark"
        @update:model-value="updateBaseParameter('auto_exposureEx', $event)"
      />
      <BlueSelect
        v-if="baseParams.auto_exposureEx === BaseExposureModeValue.Auto"
        :model-value="baseParams.max_exposure"
        :items="maxExposureOptions"
        label="Maximum Exposure Time"
        info-tooltip="Sets the longest exposure time that auto exposure may use."
        :disabled="props.disabled"
        theme="dark"
        @update:model-value="updateBaseParameter('max_exposure', $event)"
      />
      <BlueSelect
        v-if="baseParams.auto_exposureEx === BaseExposureModeValue.Manual"
        :model-value="baseParams.exposure_time"
        :items="exposureTimeOptions"
        label="Manual Exposure Time"
        info-tooltip="Sets the fixed exposure time."
        :disabled="props.disabled"
        theme="dark"
        @update:model-value="updateBaseParameter('exposure_time', $event)"
      />
    </BlueExpansiblePanel>

    <!-- Infrared -->
    <BlueExpansiblePanel
      title="Infrared Settings"
      :expanded="false"
      body-class="px-13 pt-4 pb-4"
      theme="dark"
    >
      <BlueSelect
        :model-value="advancedParams.ircut_level"
        :items="ircutLevelOptions"
        label="IRCUT Level"
        info-tooltip="Sets the signal level, Low or High, that controls the infrared cut filter."
        :disabled="props.disabled"
        theme="dark"
        @update:model-value="updateAdvancedParam('ircut_level', $event)"
      />
      <BlueSelect
        :model-value="advancedParams.ldr_level"
        :items="ldrLevelOptions"
        label="Photosensitive Level"
        info-tooltip="Sets the signal level of the light sensor, Low or High. It applies only when Video Detection Mode is Photosensitive Detection."
        :disabled="props.disabled"
        theme="dark"
        @update:model-value="updateAdvancedParam('ldr_level', $event)"
      />
      <BlueSelect
        v-if="advancedParams.led_control_mode != null"
        :model-value="advancedParams.led_control_mode"
        :items="lightPatternOptions"
        label="Light Pattern"
        info-tooltip="Chooses how the camera drives the light: Voltage Level or PWM. Voltage Level uses Light Enable Level. PWM uses the brightness sliders."
        :disabled="props.disabled"
        theme="dark"
        @update:model-value="updateAdvancedParam('led_control_mode', $event)"
      />
      <BlueSelect
        :model-value="advancedParams.lamp_type"
        :items="lampTypeOptions"
        label="Light Type"
        info-tooltip="Chooses which lamp the camera drives: Infrared, White Light or Auto."
        :disabled="props.disabled"
        theme="dark"
        @update:model-value="updateAdvancedParam('lamp_type', $event)"
      />
      <BlueSelect
        v-if="advancedParams.led_control_mode == null || advancedParams.led_control_mode === AdvancedDisplayLightControlModeValue.ElectricalLevel"
        :model-value="advancedParams.led_control_avail"
        :items="ledControlAvailOptions"
        label="Light Enable Level"
        info-tooltip="Chooses the signal level, Low or High, that turns the light on. It applies when Light Pattern is Voltage Level."
        :disabled="props.disabled"
        theme="dark"
        @update:model-value="updateAdvancedParam('led_control_avail', $event)"
      />
      <BlueSelect
        :model-value="advancedParams.led_control"
        :items="ledControlOptions"
        label="IR LED Control"
        info-tooltip="Chooses how the infrared lamp turns on: Auto, On or Off."
        :disabled="props.disabled"
        theme="dark"
        @update:model-value="updateAdvancedParam('led_control', $event)"
      />
      <BlueTooltip
        v-if="showPwmBrightness && (advancedParams.lamp_type == null || advancedParams.lamp_type === AdvancedDisplayLampTypeValue.InfraredLamp)"
        text="Sets the brightness of the infrared lamp, from 0 to 50. It applies when Light Pattern is PWM."
        theme="dark"
        class="w-full"
      >
        <BlueSlider
          name="ir_level"
          label="Infrared Brightness"
          :model-value="advancedParams.ir_level ?? 0"
          :min="0"
          :max="50"
          :step="1"
          :disabled="props.disabled"
          theme="dark"
          value-weight="regular"
          label-width="130px"
          @update:model-value="updateAdvancedParam('ir_level', $event)"
        />
      </BlueTooltip>
      <BlueTooltip
        v-if="showPwmBrightness && (advancedParams.lamp_type == null || advancedParams.lamp_type === AdvancedDisplayLampTypeValue.WhiteLight)"
        text="Sets the brightness of the white light, from 0 to 50. It applies when Light Pattern is PWM."
        theme="dark"
        class="w-full"
      >
        <BlueSlider
          name="led_level"
          label="White Light Brightness"
          :model-value="advancedParams.led_level ?? 0"
          :min="0"
          :max="50"
          :step="1"
          :disabled="props.disabled"
          theme="dark"
          value-weight="regular"
          label-width="130px"
          @update:model-value="updateAdvancedParam('led_level', $event)"
        />
      </BlueTooltip>
    </BlueExpansiblePanel>
    


    <!-- Advanced Parameters -->
    <BlueExpansiblePanel
      title="Advanced Parameters"
      :expanded="false"
      body-class="px-13 pt-4 pb-4"
      theme="dark"
    >
      <BlueSelect
        :model-value="advancedParams.mirror"
        :items="mirrorOptions"
        label="Mirror"
        info-tooltip="Mirrors the image horizontally. Choose On to mirror it."
        :disabled="props.disabled"
        theme="dark"
        @update:model-value="updateAdvancedParam('mirror', $event)"
      />
      <BlueSelect
        :model-value="advancedParams.flip"
        :items="flipOptions"
        label="Flip"
        info-tooltip="Flips the image vertically. Choose On to flip it."
        :disabled="props.disabled"
        theme="dark"
        @update:model-value="updateAdvancedParam('flip', $event)"
      />
      <BlueSelect
        :model-value="advancedParams.power_freq"
        :items="powerFreqOptions"
        label="Video Format"
        info-tooltip="Chooses NTSC or PAL. NTSC gives 30 fps and 60 Hz anti-flicker. PAL gives 25 fps and 50 Hz anti-flicker. The camera restarts."
        :disabled="props.disabled"
        theme="dark"
        @update:model-value="updateAdvancedParam('power_freq', $event)"
      />
      <BlueSelect
        :model-value="advancedParams.color_black"
        :items="colorBlackOptions"
        label="Colour/Black & White"
        info-tooltip="Chooses Color, Auto or Black and white. Auto lets the camera switch between color and black and white."
        :disabled="props.disabled"
        theme="dark"
        @update:model-value="updateAdvancedParam('color_black', $event)"
      />
      <BlueSelect
        :model-value="advancedParams.infr_detect_mode"
        :items="infrDetectModeOptions"
        label="Video Detection Mode"
        info-tooltip="Chooses how the camera detects day or night from the video."
        :disabled="props.disabled"
        theme="dark"
        @update:model-value="updateAdvancedParam('infr_detect_mode', $event)"
      />
      <BlueTooltip
        text="Sets how sensitive the camera is when it changes from color to black and white. It applies in Auto mode with Video Detection."
        theme="dark"
        class="w-full"
      >
        <BlueSlider
          name="sens_day_to_night"
          label="Color To Black Sensitivity"
          :model-value="advancedParams.sens_day_to_night ?? 0"
          :min="0"
          :max="255"
          :step="1"
          :disabled="props.disabled"
          theme="dark"
          value-weight="regular"
          label-width="130px"
          @update:model-value="updateAdvancedParam('sens_day_to_night', $event)"
        />
      </BlueTooltip>
      <BlueTooltip
        text="Sets how sensitive the camera is when it changes from black and white to color. It applies in Auto mode with Video Detection."
        theme="dark"
        class="w-full"
      >
        <BlueSlider
          name="sens_night_to_day"
          label="Black To Color Sensitivity"
          :model-value="advancedParams.sens_night_to_day ?? 0"
          :min="0"
          :max="255"
          :step="1"
          :disabled="props.disabled"
          theme="dark"
          value-weight="regular"
          label-width="130px"
          @update:model-value="updateAdvancedParam('sens_night_to_day', $event)"
        />
      </BlueTooltip>
      <BlueTooltip
        text="Sets the hour when the camera goes back to color. It applies in Time Control mode."
        theme="dark"
        class="w-full"
      >
        <BlueSlider
          name="infr_day_h"
          label="Start Time Hour"
          :model-value="advancedParams.infr_day_h ?? 0"
          :min="0"
          :max="23"
          :step="1"
          :disabled="props.disabled"
          theme="dark"
          value-weight="regular"
          label-width="130px"
          @update:model-value="updateAdvancedParam('infr_day_h', $event)"
        />
      </BlueTooltip>
      <BlueTooltip
        text="Sets the minute when the camera goes back to color. It applies in Time Control mode."
        theme="dark"
        class="w-full"
      >
        <BlueSlider
          name="infr_day_m"
          label="Start Time Minute"
          :model-value="advancedParams.infr_day_m ?? 0"
          :min="0"
          :max="59"
          :step="1"
          :disabled="props.disabled"
          theme="dark"
          value-weight="regular"
          label-width="130px"
          @update:model-value="updateAdvancedParam('infr_day_m', $event)"
        />
      </BlueTooltip>
      <BlueTooltip
        text="Sets the hour when the camera changes to black and white. It applies in Time Control mode."
        theme="dark"
        class="w-full"
      >
        <BlueSlider
          name="infr_night_h"
          label="End Time Hour"
          :model-value="advancedParams.infr_night_h ?? 0"
          :min="0"
          :max="23"
          :step="1"
          :disabled="props.disabled"
          theme="dark"
          value-weight="regular"
          label-width="130px"
          @update:model-value="updateAdvancedParam('infr_night_h', $event)"
        />
      </BlueTooltip>
      <BlueTooltip
        text="Sets the minute when the camera changes to black and white. It applies in Time Control mode."
        theme="dark"
        class="w-full"
      >
        <BlueSlider
          name="infr_night_m"
          label="End Time Minute"
          :model-value="advancedParams.infr_night_m ?? 0"
          :min="0"
          :max="59"
          :step="1"
          :disabled="props.disabled"
          theme="dark"
          value-weight="regular"
          label-width="130px"
          @update:model-value="updateAdvancedParam('infr_night_m', $event)"
        />
      </BlueTooltip>
      <BlueSelect
        :model-value="advancedParams.lens_correction"
        :items="lensCorrectionOptions"
        label="Lens Correction"
        info-tooltip="Corrects the distortion of the lens. Choose On to correct it."
        :disabled="props.disabled"
        theme="dark"
        @update:model-value="updateAdvancedParam('lens_correction', $event)"
      />
        
      <!-- The camera treats any value but 0 as automatic. The switch writes 1, so a value of 2 shows as on. -->
      <BlueSwitch
        :model-value="advancedParams.auto_iris != null && advancedParams.auto_iris !== AdvancedDisplayAutoIrisValue.Open"
        label="Automatic Aperture"
        info-tooltip="Turns on automatic lens aperture. When it is off, the camera uses a shorter minimum exposure time."
        :disabled="props.disabled"
        name="automatic-aperture"
        theme="dark"
        @update:model-value="updateAdvancedParam('auto_iris', $event ? AdvancedDisplayAutoIrisValue.Close : AdvancedDisplayAutoIrisValue.Open)"
      />
      <!-- Neither firmware (V16, V18) has wdr_sensor or wdr_level_sensor: shown only where the camera reports them. -->
      <BlueTooltip
        text="Sets the strength of the sensor wide dynamic range."
        theme="dark"
        class="w-full"
      >
        <BlueSlider
          v-if="advancedParams.wdr_level_sensor != null"
          name="wdr_level_sensor"
          label="WDR Strength"
          :model-value="advancedParams.wdr_level_sensor"
          :min="0"
          :max="255"
          :step="1"
          :disabled="props.disabled"
          theme="dark"
          value-weight="regular"
          label-width="130px"
          @update:model-value="updateAdvancedParam('wdr_level_sensor', $event)"
        />
      </BlueTooltip>
      <BlueTooltip
        text="Sets the strength of the wide dynamic range processing."
        theme="dark"
        class="w-full"
      >
        <BlueSlider
          name="wdr_level"
          label="DWDR Strength"
          :model-value="advancedParams.wdr_level ?? 0"
          :min="0"
          :max="255"
          :step="1"
          :disabled="props.disabled"
          theme="dark"
          value-weight="regular"
          label-width="130px"
          @update:model-value="updateAdvancedParam('wdr_level', $event)"
        />
      </BlueTooltip>
      <BlueSwitch
        v-if="advancedParams.wdr_sensor != null"
        :model-value="advancedParams.wdr_sensor === AdvancedDisplayWDRSensorValue.Open"
        label="WDR"
        info-tooltip="Turns on sensor wide dynamic range for scenes with bright and dark areas."
        :disabled="props.disabled"
        name="wdr-enable"
        theme="dark"
        @update:model-value="updateAdvancedParam('wdr_sensor', $event ? AdvancedDisplayWDRSensorValue.Open : AdvancedDisplayWDRSensorValue.Close)"
      />
      <BlueSelect
        :model-value="advancedParams.hlc_enable"
        :items="hlcOptions"
        label="HLC"
        info-tooltip="Sets the level of highlight compensation that tones down very bright spots. Off turns it off."
        :disabled="props.disabled"
        theme="dark"
        @update:model-value="updateAdvancedParam('hlc_enable', $event)"
      />
      <BlueSelect
        :model-value="advancedParams.anti_flicker"
        :items="antiFlickerOptions"
        label="Anti Flicker"
        info-tooltip="Reduces flicker from artificial lights."
        :disabled="props.disabled"
        theme="dark"
        @update:model-value="updateAdvancedParam('anti_flicker', $event)"
      />
      <!-- Scene mode is read off the advanced parameters: the base parameter's own does not take. -->
      <BlueSelect
        :model-value="advancedParams.scene_mode"
        :items="sceneModeOptions"
        label="Scene Mode"
        info-tooltip="Chooses a preset of image settings for the scene."
        :disabled="props.disabled"
        theme="dark"
        @update:model-value="updateAdvancedParam('scene_mode', $event)"
      />

        
      <BlueSelect
        info-tooltip="Rotates the image. This restarts the camera."
        :model-value="baseParams.rotate"
        :items="rotateOptions"
        label="Image Rotation"
        :disabled="props.disabled"
        theme="dark"
        @update:model-value="updateBaseParameter('rotate', $event)"
      />

      <BlueSelect
        :model-value="baseParams.antiFog"
        :items="antiFogOptions"
        label="Dehaze"
        info-tooltip="Reduces haze and fog in the image."
        :disabled="props.disabled"
        theme="dark"
        @update:model-value="updateBaseParameter('antiFog', $event)"
      />

      <!-- Restore Advanced Image Parameters -->
      <div class="flex justify-end">
        <BlueTooltip
          text="Resets the advanced image settings to the camera defaults."
          theme="dark"
        >
          <BlueButton
            theme="dark"
            :loading="processingAdvancedRestore"
            :disabled="props.disabled || processingAdvancedRestore"
            @click="doRestoreAdvanced"
          >
            {{ processingAdvancedRestore ? "Processing..." : "Restore defaults" }}
          </BlueButton>
        </BlueTooltip>
      </div>
    </BlueExpansiblePanel>
  </div>
</template>

<script setup lang="ts">

import {
    type BaseParameterSetting,
    type CameraControl,
    type AdvancedParameterSetting,
    BaseManualAGainEnableValue,
    BaseManualDGainEnableValue,
    AdvancedDisplayColorBlackValue,
    BaseAntiFogValue,
    BaseAutoExposureStrategyModeValue,
    BaseExposureModeValue,
    BaseExposureTimeValue,
    BaseAutoWhiteBalanceModeValue,
    BaseAutoWhiteBalanceSceneValue,
    BaseMaxExposureValue,
    BaseRotateValue,
    AdvancedDisplayFlipValue,
    AdvancedDisplayInfrDetectModeValue,
    AdvancedDisplayLensCorrectionValue,
    AdvancedDisplayMirrorValue,
    AdvancedDisplayPowerFreqValue,
    AdvancedDisplayIRCUTLevelValue,
    AdvancedDisplayAntiflickerValue,
    AdvancedDisplayAutoIrisValue,
    AdvancedDisplayLampTypeValue,
    AdvancedDisplayLightControlModeValue,
    AdvancedDisplayLDRLevelValue,
    AdvancedDisplayLedControlAvailValue,
    AdvancedDisplayWDRSensorValue,
    AdvancedDisplayHlcEnableValue,
    AdvancedDisplayLowFramerateValue,
    AdvancedDisplayLedControlValue,  
    AdvancedDisplaySceneModeValue
} from '@/bindings/br4kcam'


import {
  BlueButton,
  BlueExpansiblePanel,
  BlueSlider,
  BlueSwitch,
  BlueTooltip,
} from '@bluerobotics/bluevue'
import BlueSelect from '@/components/common/BlueSelect.vue'
import { enumToOptions } from '@/utils/enumUtils'
import { backendClient } from '@/utils/backendClient'
import { useCameraState } from '@/utils/useCameraState'
import { createPendingFields } from '@/utils/pendingFields'
import type { OnePushAwbStatus } from '@/bindings/br4kcam_api'
import { computed, ref, toRef, watch } from 'vue'

const props = defineProps<{
  selectedCameraUuid: string | null
  disabled: boolean
  onePushAwb?: OnePushAwbStatus | null
}>()

const wbBusy = computed(() => props.onePushAwb != null)
const onePushLabel = computed(() => {
  if (props.onePushAwb != null) return 'Processing...'
  return 'One-Push White Balance'
})

const processingBaseRestore = ref(false)
const processingAdvancedRestore = ref(false)

// Advanced parameters
const baseParams = ref<BaseParameterSetting>({
  hue: null,
  brightness: null,
  sharpness: null,
  contrast: null,
  saturation: null,
  gamma: null,
  blc_level: null,
  max_exposure: null,
  set_default: null,
  antiFog: null,
  frameTurbo: null,
  frameTurbo_pro: null,
  sceneMode: null,
  AE_strategy_mode: null,
  auto_exposureEx: null,
  exposure_time: null,
  auto_awb: null,
  awb_red: null,
  awb_green: null,
  awb_blue: null,
  awb_auto_mode: null,
  wb_temp: null,
  awb_style_red: null,
  awb_style_green: null,
  awb_style_blue: null,
  auto_gain_mode: null,
  auto_DGain_max: null,
  auto_AGain_max: null,
  max_sys_gain: null,
  manual_AGain_enable: null,
  manual_AGain: null,
  manual_DGain_enable: null,
  manual_DGain: null,
  rotate: null
})
const advancedParams = ref<AdvancedParameterSetting>({
  mirror: null,
  flip: null,
  power_freq: null,
  color_black: null,
  infr_detect_mode: null,
  sens_day_to_night: null,
  sens_night_to_day: null,
  infr_day_h: null,
  infr_day_m: null,
  infr_night_h: null,
  infr_night_m: null,
  lens_correction: null,
  wdr_level: null,
  ircut_level: null,
  ldr_level: null,
  led_control_mode: null,
  lamp_type: null,
  led_control_avail: null,
  ir_level: null,
  led_level: null,
  led_control: null,
  auto_iris: null,
  irisLevel: null,
  noiseReduction: null,
  wdr_sensor: null,
  wdr_level_sensor: null,
  hlc_enable: null,
  low_farme_rate: null,
  _2DNR_level: null,
  anti_flicker: null,
  scene_mode: null,
  onceAWB: null,
  set_default: null
})

// Generate options using enum utilities
const sceneModeOptions = enumToOptions(AdvancedDisplaySceneModeValue)
const autoExposureStrategyModeOptions = enumToOptions(BaseAutoExposureStrategyModeValue)
const exposureModeOptions = enumToOptions(BaseExposureModeValue)
// Named by the variant, not the value: 1/100000 s goes to the camera as 34464.
const exposureLabel = (variant: string): string => {
  const denominator = variant.slice(1)
  return denominator === '1' ? '1 s' : `1/${denominator} s`
}
const exposureTimeOptions = enumToOptions(BaseExposureTimeValue).map(option => ({
  ...option,
  name: exposureLabel(BaseExposureTimeValue[option.value])
}));
const maxExposureOptions = enumToOptions(BaseMaxExposureValue).map(option => ({
  ...option,
  name: exposureLabel(BaseMaxExposureValue[option.value])
}));
const autoWhiteBalanceModeOptions = enumToOptions(BaseAutoWhiteBalanceModeValue)
const autoWhiteBalanceSceneOptions = enumToOptions(BaseAutoWhiteBalanceSceneValue).map(option => ({
  ...option,
  name: ['Green water', 'Blue water'][option.value]
}))
const rotateOptions = enumToOptions(BaseRotateValue).map(option => ({
  ...option,
  name: option.value === 0 ? 'No Rotation' : `${option.value * 90}°`
}));
// The camera's value 1 is on and 0 is off. The generated enums name them the other way round.
const onOffOptions = (options: { value: number; name: string }[]) =>
  options.map(option => ({ ...option, name: option.value === 1 ? 'On' : 'Off' }))
// The camera's web UI calls these Low and High.
const lowHighOptions = (options: { value: number; name: string }[]) =>
  options.map(option => ({ ...option, name: option.value === 1 ? 'High' : 'Low' }))
const antiFogOptions = onOffOptions(enumToOptions(BaseAntiFogValue))
const mirrorOptions = onOffOptions(enumToOptions(AdvancedDisplayMirrorValue))
const flipOptions = onOffOptions(enumToOptions(AdvancedDisplayFlipValue))
const powerFreqOptions = enumToOptions(AdvancedDisplayPowerFreqValue)
const infrDetectModeOptions = enumToOptions(AdvancedDisplayInfrDetectModeValue)
const lensCorrectionOptions = onOffOptions(enumToOptions(AdvancedDisplayLensCorrectionValue))
const ircutLevelOptions = lowHighOptions(enumToOptions(AdvancedDisplayIRCUTLevelValue))
const ldrLevelOptions = lowHighOptions(enumToOptions(AdvancedDisplayLDRLevelValue))
const lampTypeOptions = enumToOptions(AdvancedDisplayLampTypeValue).map(option => ({
  ...option,
  name: ['Infrared', 'White Light', 'Auto'][option.value]
}))
const ledControlAvailOptions = lowHighOptions(enumToOptions(AdvancedDisplayLedControlAvailValue))
const ledControlOptions = enumToOptions(AdvancedDisplayLedControlValue).map(option => ({
  ...option,
  name: ['Auto', 'On', 'Off'][option.value]
}))
const colorBlackOptions = enumToOptions(AdvancedDisplayColorBlackValue).map(option => ({
  ...option,
  name: ['Color', 'Auto', 'Black and white'][option.value]
}))
const antiFlickerOptions = enumToOptions(AdvancedDisplayAntiflickerValue).map(option => ({
  ...option,
  name: ['Close', 'Auto', '50HZ', '60HZ'][option.value]
}))
const lightPatternOptions = enumToOptions(AdvancedDisplayLightControlModeValue).map(option => ({
  ...option,
  name: ['Voltage Level', 'PWM'][option.value]
}))
// In the order of the camera's web UI.
const hlcOptions = [
  [AdvancedDisplayHlcEnableValue.Close, 'Off'],
  [AdvancedDisplayHlcEnableValue.Low, 'Low'],
  [AdvancedDisplayHlcEnableValue.MiddleLow, 'Middle Low'],
  [AdvancedDisplayHlcEnableValue.Middle, 'Middle'],
  [AdvancedDisplayHlcEnableValue.MiddleHigh, 'Middle High'],
  [AdvancedDisplayHlcEnableValue.Open, 'High'],
].map(([value, name]) => ({ value: value as number, name: name as string }))
const showPwmBrightness = computed(
  () => advancedParams.value.led_control_mode == null
    || advancedParams.value.led_control_mode === AdvancedDisplayLightControlModeValue.PWM
)

const imageRequestGeneration = ref(0)
const pendingBase = createPendingFields<keyof BaseParameterSetting, unknown>()
const pendingAdvanced = createPendingFields<keyof AdvancedParameterSetting, unknown>()

const applyCameraStateEvent = (body: unknown) => {
  if (!props.selectedCameraUuid) return
  if (typeof body !== 'object' || body === null) return

  const data = body as Record<string, unknown>
  if (data.camera_uuid !== props.selectedCameraUuid) return

  if (data.base_parameters) {
    baseParams.value = pendingBase.mergeRemote(
      data.base_parameters as BaseParameterSetting,
    )
  }
  if (data.advanced_parameters) {
    advancedParams.value = pendingAdvanced.mergeRemote(
      data.advanced_parameters as AdvancedParameterSetting,
    )
  }
}

useCameraState(toRef(props, 'selectedCameraUuid'), applyCameraStateEvent)

watch(
  () => props.selectedCameraUuid,
  () => {
    imageRequestGeneration.value += 1
    pendingBase.clear()
    pendingAdvanced.clear()
    processingBaseRestore.value = false
    processingAdvancedRestore.value = false
  },
)

// eslint-disable-next-line @typescript-eslint/no-explicit-any
const updateBaseParameter = (param: keyof BaseParameterSetting, value: any) => {
  if (!props.selectedCameraUuid) {
    return
  }

  const cameraUuid = props.selectedCameraUuid
  const generation = imageRequestGeneration.value
  const previous = baseParams.value[param]
  const { token, epoch } = pendingBase.begin(param, previous, value)
  baseParams.value = { ...baseParams.value, [param]: value }

  const payload = {
    camera_uuid: cameraUuid,
    action: "setImageAdjustment",
    json: {
      [param]: value,
    },
  }

  console.log(payload)

  backendClient.request('POST', '/camera/control', payload)
    .then(data => {
      if (
        props.selectedCameraUuid !== cameraUuid ||
        generation !== imageRequestGeneration.value
      ) {
        return
      }
      const incoming = data as BaseParameterSetting
      pendingBase.settleSuccess(param, token, epoch, () => {
        baseParams.value = pendingBase.mergeRemote(incoming)
      })
    })
    .catch(error => {
      console.error(`Error sending ${String(param)} control with value '${value}':`, error.message)
      if (
        props.selectedCameraUuid !== cameraUuid ||
        generation !== imageRequestGeneration.value
      ) {
        return
      }
      pendingBase.settleFail(
        param,
        token,
        epoch,
        (attempted) => baseParams.value[param] === attempted,
        (prev) => {
          baseParams.value = { ...baseParams.value, [param]: prev as BaseParameterSetting[typeof param] }
        },
      )
    })
}

const doWhiteBalance = async () => {
  if (!props.selectedCameraUuid || props.disabled || wbBusy.value) {
    return
  }

  const payload: CameraControl = {
    camera_uuid: props.selectedCameraUuid,
    action: "setImageAdjustmentEx",
    json: {
      onceAWB: 1,
    } as AdvancedParameterSetting,
  }

  backendClient.request('POST', '/camera/control', payload)
    .catch(error => {
      console.error("Error sending onceAWB control:", error.message)
    })
}

const doRestoreBase = async () => {
  if (!props.selectedCameraUuid) {
    return
  }

  processingBaseRestore.value = true

  const cameraUuid = props.selectedCameraUuid
  const generation = imageRequestGeneration.value
  pendingBase.beginRestore()
  const payload: CameraControl = {
    camera_uuid: cameraUuid,
    action: "setImageAdjustment",
    json: {
      set_default: 1,
    } as BaseParameterSetting,
  }

  backendClient
    .request('POST', '/camera/control', payload)
    .then(data => {
      if (
        props.selectedCameraUuid !== cameraUuid ||
        generation !== imageRequestGeneration.value
      ) {
        return
      }
      baseParams.value = pendingBase.mergeRemote(data as BaseParameterSetting)
    })
    .catch(error => {
      console.error("Error sending base image restore control:", error.message)
    })
    .finally(() => {
      if (generation !== imageRequestGeneration.value) return
      processingBaseRestore.value = false
    })
}

// eslint-disable-next-line @typescript-eslint/no-explicit-any
const updateAdvancedParam = (param: keyof AdvancedParameterSetting, value: any) => {
  if (!props.selectedCameraUuid) return

  const cameraUuid = props.selectedCameraUuid
  const generation = imageRequestGeneration.value
  const previous = advancedParams.value[param]
  const { token, epoch } = pendingAdvanced.begin(param, previous, value)
  advancedParams.value = { ...advancedParams.value, [param]: value }

  const payload: CameraControl = {
    camera_uuid: cameraUuid,
    action: "setImageAdjustmentEx",
    json: { [param]: value } as AdvancedParameterSetting
  }

  backendClient.request('POST', '/camera/control', payload)
    .then(data => {
      if (
        props.selectedCameraUuid !== cameraUuid ||
        generation !== imageRequestGeneration.value
      ) {
        return
      }
      const incoming = data as AdvancedParameterSetting
      pendingAdvanced.settleSuccess(param, token, epoch, () => {
        advancedParams.value = pendingAdvanced.mergeRemote(incoming)
      })
    })
    .catch(error => {
      console.error(`Error updating ${param}:`, error.message)
      if (
        props.selectedCameraUuid !== cameraUuid ||
        generation !== imageRequestGeneration.value
      ) {
        return
      }
      pendingAdvanced.settleFail(
        param,
        token,
        epoch,
        (attempted) => advancedParams.value[param] === attempted,
        (prev) => {
          advancedParams.value = {
            ...advancedParams.value,
            [param]: prev as AdvancedParameterSetting[typeof param],
          }
        },
      )
    })
}

const doRestoreAdvanced = async () => {
  if (!props.selectedCameraUuid) return

  processingAdvancedRestore.value = true

  const cameraUuid = props.selectedCameraUuid
  const generation = imageRequestGeneration.value
  pendingAdvanced.beginRestore()
  const payload: CameraControl = {
    camera_uuid: cameraUuid,
    action: "setImageAdjustmentEx",
    json: { set_default: 1 } as AdvancedParameterSetting
  }

  backendClient.request('POST', '/camera/control', payload)
    .then(data => {
      if (
        props.selectedCameraUuid !== cameraUuid ||
        generation !== imageRequestGeneration.value
      ) {
        return
      }
      advancedParams.value = pendingAdvanced.mergeRemote(data as AdvancedParameterSetting)
    })
    .catch(error => {
      console.error("Error restoring advanced parameters:", error.message)
    })
    .finally(() => {
      if (generation !== imageRequestGeneration.value) return
      processingAdvancedRestore.value = false
    })
}

</script>
