# Roomform

A local room correction studio for speakers. Open the app in a current desktop browser. Microphone capture needs localhost or HTTPS.

## Run

Use Node 22.12 or later. Run `npm ci`, then `npm run dev`. Open the URL printed by Vite. Run `npm run build` for a static site in `dist/`. The compiled Rust module is included.

## Measure

1. Place the microphone at your listening position. Turn the speakers down.
2. Select the input and speak briefly during **Check microphone**. Play the quiet test tone. Confirm you can hear it at a comfortable level.
3. Start the sweep. Keep the room quiet and the tab active. Stop ends the session audio. The microphone never feeds the speakers.
4. Review the relative response and the proposed cuts. Open a local song to switch between original and corrected playback.
5. Export the profile as JSON. It contains 81 relative levels at frequencies of 40 × 2^(index/10) Hz and peak filter settings. Demo exports include the source “demo”.

The capture uses one microphone position and the default speaker output. It includes the speaker, room, and microphone response. It cannot measure calibrated sound pressure or correct other apps. Device processing can affect results. Use the same listening position and speaker settings when comparing runs. Session data stays in memory until you leave. No accounts, uploads, sample music, or server API.

## DSP

A four-second logarithmic sweep covers 30 Hz to 12 kHz. A silent-output AudioWorklet collects mono input. A worker runs RustFFT through wasm-bindgen. It rejects clipped, weak, incomplete, and poorly correlated captures. Band energy ratios use one-third-octave smoothing and a midrange reference. At most three separated bass peaks below 500 Hz receive cuts, capped at 4 dB each. The displayed curve shows the input response. Listening uses Web Audio peaking filters.

Run `npm test` with Rust installed. To rebuild the included browser module:

    rustup target add wasm32-unknown-unknown
    cargo install wasm-bindgen-cli --version 0.2.130 --locked
    npm run dsp
    npm run build
