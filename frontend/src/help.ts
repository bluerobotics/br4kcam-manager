/** What a control is, how to use it, and when to use it. One place, so the wording stays in one hand. */
export interface Help {
  what: string
  how: string
  when: string
}

export const HELP = {
  mode: {
    what: 'This switch chooses which exposure settings the camera sets and which settings you set.',
    how: 'Choose P to set neither, S to set the shutter only, or M to set shutter and ISO.',
    when: 'Use P for normal dives, S to keep a fixed shutter in moving scenes, and M for a fixed look.',
  },
  shutter: {
    what: 'The shutter is the time the sensor collects light for each frame.',
    how: 'A shorter time, such as 1/1000 s, freezes motion and makes the picture darker.',
    when: 'Use a short time when the vehicle or the subject moves fast, and a long time in dim water.',
  },
  iso: {
    what: 'ISO is the gain that the camera applies to the sensor signal.',
    how: 'A higher ISO makes the picture brighter and adds more noise (grain).',
    when: 'Raise ISO only when a shutter that is short enough leaves the picture too dark.',
  },
  exposureComp: {
    what: 'Exposure compensation is a brightness offset that the camera adds to its automatic exposure.',
    how: 'Choose a positive EV step for a brighter picture and a negative EV step for a darker picture.',
    when: 'Use a negative value on bright sand or white subjects, and a positive value on dark scenes.',
  },
  maxIso: {
    what: 'Max ISO is the highest gain that the camera may choose by itself.',
    how: 'A lower limit gives less noise and a darker picture in dim water.',
    when: 'Set a low limit for clean video in clear water, and a high limit to see in dark water.',
  },
  slowestShutter: {
    what: 'The slowest shutter is the longest exposure time that the camera may choose by itself.',
    how: 'A shorter limit reduces motion blur and makes the camera raise ISO sooner.',
    when: 'Use a short limit on a moving vehicle, and a long limit when the vehicle holds still.',
  },
  focus: {
    what: 'Focus moves the lens to set the distance at which the picture is sharp.',
    how: 'Move the slider towards Near for close subjects and towards Far for distant subjects.',
    when: 'Adjust focus when the subject distance changes, or when the water changes how sharp the picture looks.',
  },
  zoom: {
    what: 'Zoom changes the lens between a wide view and a closer view.',
    how: 'Move the slider to a higher value for a closer view, shown as a multiple such as 2.0x.',
    when: 'Use the wide end for more light and a wide view, and zoom in to inspect a subject.',
  },
  tilt: {
    what: 'Tilt turns the camera mount up or down, in degrees.',
    how: 'Move the slider to a positive or negative angle. The limits come from the mount setup.',
    when: 'Use tilt to look at the seabed or at a structure without a vehicle pitch change.',
  },
  stabilizeMount: {
    what: 'Stabilize mount lets the autopilot move the tilt servo to hold the camera angle while the vehicle pitches.',
    how: 'Turn it on to stabilize. A change restarts the autopilot, so the page asks you to confirm. It is off-limits while the vehicle is armed.',
    when: 'Use it for a steady view while the vehicle pitches. Turn it off for a brushless PWM mount.',
  },
  whiteBalanceMode: {
    what: 'White balance changes the colors of the picture so that water and white objects look natural.',
    how: 'Choose Auto for automatic, Kelvin for a light temperature, or Manual for red, green and blue gains.',
    when: 'Use Auto for normal dives and a fixed mode when the color changes during a pass.',
  },
  water: {
    what: 'This switch tells automatic white balance which water color to expect.',
    how: 'Choose Green for lakes and coasts, and Blue for the open sea.',
    when: 'Choose the water that looks most like your site, then check the colors on a known object.',
  },
  rgb: {
    what: 'Each slider sets the gain of one color channel, from 0 to 255.',
    how: 'A higher red gain adds red, and the same rule applies to green and blue.',
    when: 'Use these sliders when water color is strong and a fixed correction gives stable color.',
  },
  temperature: {
    what: 'Temperature sets the white balance for a light of a given color temperature, in kelvin (K).',
    how: 'A lower value fits warm, yellow light. A higher value fits cool, blue light.',
    when: 'Use it to hold a fixed color when your vehicle lights are the main light source.',
  },
  onePush: {
    what: 'This button measures the scene one time and holds the result as manual gains.',
    how: 'Point the camera at a neutral (white or gray) subject in good light, then press the button.',
    when: 'Use it at depth near your work site. It may fail on a very dark scene.',
  },
} satisfies Record<string, Help>
