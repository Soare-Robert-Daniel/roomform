# Roomform

A local room correction studio for speakers. Open the app in a current desktop browser. Microphone capture needs localhost or HTTPS.

## Run

Use Node 22.12 or later. Run `npm ci`, then `npm run dev`. Open the URL printed by Vite. Run `npm run build` for a static site in `dist/`. The compiled Rust module is included.

## Measure

1. Place the microphone at your listening position. Turn the speakers down.
2. Select the input and speak briefly during **Check microphone**. Play the quiet test tone. Confirm you can hear it at a comfortable level.
3. Start the sweep. Keep the room quiet and the tab active. Stop ends the session audio. The microphone never feeds the speakers.
4. Review the relative response and the proposed cuts. Play a bundled track or open a local song to switch between original and corrected playback.
5. Export the profile as JSON. It contains 81 relative levels at frequencies of 40 × 2^(index/10) Hz and peak filter settings. Demo exports include the source “demo”.

The capture uses one microphone position and the default speaker output. It includes the speaker, room, and microphone response. It cannot measure calibrated sound pressure or correct other apps. Device processing can affect results. Use the same listening position and speaker settings when comparing runs. The latest successful response and sweep correlation are saved on this browser for reuse. Raw microphone audio stays in memory. Skip setup checks to go directly to Measure. Skip the sweep to reuse the saved measurement or explore labeled demo data. No accounts, uploads, or server API.

## DSP

A four-second logarithmic sweep covers 30 Hz to 12 kHz. A silent-output AudioWorklet collects mono input. A worker runs RustFFT through wasm-bindgen. It rejects clipped, weak, incomplete, and poorly correlated captures. Band energy ratios use one-third-octave smoothing and a midrange reference. By default, up to three bass peaks through 500 Hz receive cuts of up to 4 dB each at Q 1.4. Listening uses Web Audio peaking filters.

Run `npm test` with Rust installed. To rebuild the included browser module:

    rustup target add wasm32-unknown-unknown
    cargo install wasm-bindgen-cli --version 0.2.130 --locked
    npm run dsp
    npm run build

## Targets and listening tracks

Flat is the default. Gentle tilt falls 0.65 dB per octave. The Harman-style preset combines a 4 dB bass shelf with a mild tilt. Cinema uses a 6 dB bass shelf. These are Roomform interpretations of common loudspeaker target shapes. The dotted line is the goal. The dashed prediction models the playback filters at 48 kHz. A new measurement is needed to verify the acoustic result. Band notes compare average measured levels with the selected target. [Target curve background](https://www.dirac.com/resources/target-curve).

The player includes unedited recordings by Kevin MacLeod, distributed under [Creative Commons Attribution 4.0](https://creativecommons.org/licenses/by/4.0/). [Local Forecast](https://incompetech.com/music/royalty-free/index.html?isrc=USUAN1300010) and [Carefree](https://incompetech.com/music/royalty-free/index.html?isrc=USUAN1400037) play from the local app. The library also includes Canon in D Major, Gymnopédie No. 1, Cut Trance, Variation on Egmont, and Movement Proposition. Select a track by genre to see its listening cue and source credit. The B setting applies EQ during playback.

The sweep also includes a quiet tail for a midrange decay estimate at the microphone. Roomform deconvolves the sweep, tapers the response to approximately 250 Hz–4 kHz, and fits the −5 to −25 dB energy decay to estimate a 60 dB decay time. It withholds the estimate when the noise floor, recording length, or fit is insufficient. The saved response and JSON export include the estimate when available. This single-position reading cannot identify a distinct echo.
