<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512" viewBox="0 0 512 512">
  <title>OmaInk</title>
  <desc>A tablet seen from the front, its face in the main color with a strip of three swatches down its right edge, light to dark, and a stroke of ink sweeping in from the left that darkens as it dries, each piece with a hard shadow.</desc>
  <defs>
    <linearGradient id="face" x1="0" y1="0" x2="1" y2="1">
      <stop stop-color="{{ icon_main }}"/>
      <stop offset="1" stop-color="{{ icon_main_end }}"/>
    </linearGradient>
    <!-- The ink, laid over a stroke in the main color: a pale tint of it
         where it runs off the tablet (paper over it; the tablet's edge is at
         .35 of the stroke), then stepping through the strip's three shades
         to one darker at the nib (contrast over it, as the strip's are). -->
    <linearGradient id="fresh" x1="13.67" y1="0" x2="313.23" y2="0" gradientUnits="userSpaceOnUse">
      <stop stop-color="{{ icon_paper }}" stop-opacity=".8"/>
      <stop offset=".25" stop-color="{{ icon_paper }}" stop-opacity=".6"/>
      <stop offset=".38" stop-color="{{ icon_paper }}" stop-opacity="0"/>
    </linearGradient>
    <linearGradient id="dry" x1="13.67" y1="0" x2="313.23" y2="0" gradientUnits="userSpaceOnUse">
      <stop offset=".35" stop-color="{{ icon_contrast }}" stop-opacity="0"/>
      <stop offset=".5" stop-color="{{ icon_contrast }}" stop-opacity=".25"/>
      <stop offset=".65" stop-color="{{ icon_contrast }}" stop-opacity=".5"/>
      <stop offset=".8" stop-color="{{ icon_contrast }}" stop-opacity=".72"/>
      <stop offset="1" stop-color="{{ icon_contrast }}" stop-opacity=".88"/>
    </linearGradient>
    <clipPath id="tablet">
      <path d="M117.76 31.57C117.76 21.67 125.78 13.66 135.67 13.66H480.43C490.33 13.66 498.34 21.67 498.34 31.57V480.43C498.34 490.32 490.33 498.34 480.43 498.34H135.67C125.78 498.34 117.76 490.32 117.76 480.43Z"/>
    </clipPath>
    <path id="stroke" d="M16.08 292.82C9.56 308.19 16.72 325.93 32.09 332.45C47.45 338.97 65.2 331.81 71.72 316.44ZM310.56 219.87C317.41 204.65 310.62 186.76 295.4 179.91C280.18 173.06 262.29 179.85 255.44 195.07ZM71.72 316.44C90.87 271.34 109.01 258.31 117.23 255.79C121.23 254.56 128.67 254.26 138.14 268.76L188.76 235.73C170.46 207.69 138.28 186.12 99.52 197.99C64.98 208.57 37.23 243 16.08 292.82ZM138.14 268.76C156.2 296.44 187.55 318.24 225.81 308.72C260.89 300 289.18 267.38 310.56 219.87L255.44 195.07C236.52 237.11 218.91 248.15 211.23 250.06C206.74 251.18 198.46 250.59 188.76 235.73Z"/>
  </defs>
  <g transform="translate(256 256) scale(.86) translate(-256 -256)">
    <!-- The tablet; one hard shadow, as Hype's slides. -->
    <path d="M117.76 31.57C117.76 21.67 125.78 13.66 135.67 13.66H480.43C490.33 13.66 498.34 21.67 498.34 31.57V480.43C498.34 490.32 490.33 498.34 480.43 498.34H135.67C125.78 498.34 117.76 490.32 117.76 480.43Z" fill="{{ icon_shadow }}" transform="translate(0 8)"/>
    <path d="M117.76 31.57C117.76 21.67 125.78 13.66 135.67 13.66H480.43C490.33 13.66 498.34 21.67 498.34 31.57V480.43C498.34 490.32 490.33 498.34 480.43 498.34H135.67C125.78 498.34 117.76 490.32 117.76 480.43Z" fill="url(#face)"/>
    <!-- The swatch strip down the right edge: three shades of the main
         color, each a step darker, as the logo's are of its lavender. -->
    <g clip-path="url(#tablet)">
      <rect x="377.45" y="136.34" width="120.89" height="362.67" fill="{{ icon_main }}"/>
      <rect x="377.45" y="136.34" width="120.89" height="120.89" fill="{{ icon_contrast }}" opacity=".25"/>
      <rect x="377.45" y="257.23" width="120.89" height="120.89" fill="{{ icon_contrast }}" opacity=".5"/>
      <rect x="377.45" y="378.12" width="120.89" height="120.89" fill="{{ icon_contrast }}" opacity=".72"/>
    </g>
    <!-- The ink stroke, with its own hard shadow. -->
    <use href="#stroke" fill="{{ icon_shadow }}" transform="translate(0 8)"/>
    <use href="#stroke" fill="{{ icon_main }}"/>
    <use href="#stroke" fill="url(#fresh)"/>
    <use href="#stroke" fill="url(#dry)"/>
  </g>
</svg>
