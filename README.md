# Roomform

A local room correction studio for speakers. Open the app in a current desktop browser. Microphone capture needs localhost or HTTPS.

## Run

Use Node 22.12 or later. Run `npm ci`, then `npm run dev`. Open the URL printed by Vite. Run `npm run build` for a static site in `dist/`. The compiled Rust module is included.

## Measure

1. Place the microphone at your listening position. Turn the speakers down.
2. Select the input and speak briefly during **Check microphone**. Play the quiet test tone. Confirm you can hear it at a comfortable level.
3. Choose a rising tone, pink noise, or white noise and start the test. Keep the room quiet and the tab active. Stop ends the session audio. The microphone never feeds the speakers.
4. Review the relative response and the proposed cuts. Play a bundled track or open a local song to switch between original and corrected playback.
5. Export the profile as JSON. It contains 81 relative levels at frequencies of 40 × 2^(index/10) Hz and peak filter settings. Demo exports include the source “demo”.

The capture uses one microphone position and the selected speaker output. It includes the speaker, room, and microphone response. It cannot measure calibrated sound pressure or correct other apps. Device processing can affect results. Use the same listening position and speaker settings when comparing runs. The latest successful response and sweep correlation are saved on this browser for reuse. Raw microphone audio stays in memory. Skip setup checks to go directly to Measure. Skip the sweep to reuse the saved measurement or explore labeled demo data. No accounts, uploads, or server API.

## DSP

A four-second logarithmic sweep covers 30 Hz to 12 kHz. A silent-output AudioWorklet collects mono input. A worker runs RustFFT through wasm-bindgen. It rejects clipped, weak, incomplete, and poorly correlated captures. The analysis keeps a 1/48-octave curve (40 Hz–10 kHz) with variable smoothing like REW: 1/48 octave below 100 Hz, 1/6 at 1 kHz, 1/3 at 10 kHz, referenced to 500 Hz–2 kHz. Narrow room modes keep their real height and width. The chart shows 1/10-octave points; exports add `detailLevels`. The default Auto match places a filter on the worst peak, sets its Q from the peak's width, then refines frequency, gain and Q of all filters together (REW and AutoEq style). Peaks count three times more than dips. Narrow cancellation nulls are left alone. Boosts are off by default and, when allowed, only fill wide dips below 300 Hz. Limits follow WiiM RoomFit: flatness, top frequency, band count (up to 10), deepest cut, max boost and width. Listening uses Web Audio peaking filters. `npm test` runs the Rust tests and `scripts/algo-check.ts` on the demo room.

Run `npm test` with Rust installed. To rebuild the included browser module:

    rustup target add wasm32-unknown-unknown
    cargo install wasm-bindgen-cli --version 0.2.130 --locked
    npm run dsp
    npm run build

## Targets and listening tracks

Flat is the default. Gentle tilt falls 0.65 dB per octave. The Roomform house preset combines a 4 dB bass shelf with a mild tilt. Cinema uses a 6 dB bass shelf. Additional presets reproduce the [HouseCurve B&K and Harman-inspired shapes](https://housecurve.com/docs/tuning/target_curve) relative to 1 kHz and the [REW subwoofer example](https://www.roomeqwizard.com/help/help_en-GB/html/dialogs/housecurvehelp.html). Peak-based EQ cuts individual peaks. Greedy least-squares EQ evaluates overlapping cuts against the full target. The dotted line is the goal. The dashed prediction models the playback filters at 48 kHz. In Optimize, Measure with correction repeats the original test with the selected filters. The second recording appears as a separate trace and exports with the baseline. Band notes compare average measured levels with the selected target. [Target curve background](https://www.dirac.com/resources/target-curve).

The player includes recordings by Kevin MacLeod, distributed under [Creative Commons Attribution 4.0](https://creativecommons.org/licenses/by/4.0/). The library includes seven full tracks and 14 locally bundled 45-second excerpts with short fades. Select a track by genre to see its listening cue and source credit. The B setting applies EQ during playback. Recommended picks rank tracks by estimated power removed by the current filters, using offline spectra of the actual bundled audio. To regenerate the spectra, run the command in scripts/fingerprint.py.

The sweep also includes a quiet tail for a midrange decay estimate at the microphone. Roomform deconvolves the sweep, tapers the response to approximately 250 Hz–4 kHz, and fits the −5 to −25 dB energy decay to estimate a 60 dB decay time. It withholds the estimate when the noise floor, recording length, or fit is insufficient. The saved response and JSON export include the estimate when available. This single-position reading cannot identify a distinct echo.

## WebMCP

Open the studio on localhost or HTTPS in a WebMCP-capable browser. A connected browser assistant can discover seven page tools. For example, ask it to open the demo, choose fuller drums and bass, and select Carefree for comparison. Press Play in the studio to listen.

| Tool | Purpose |
| --- | --- |
| `roomform_get_state` | Read the current step, response source, correction settings, filters and playback selection. |
| `roomform_list_tracks` | Get track IDs, genres and listening cues. |
| `roomform_open_demo` | Open an example response from idle setup. |
| `roomform_choose_target` | Select a target while adjusting sound. |
| `roomform_open_listen` | Move from Optimize to Compare playback. |
| `roomform_select_track` | Select a bundled track in Listen. |
| `roomform_compare` | Switch between original and corrected audio in Listen. |

Registration uses the browser's WebMCP API. Microphone capture and sweep playback remain user-operated. The regular interface works in browsers without WebMCP. See [Chrome's WebMCP API documentation](https://developer.chrome.com/docs/ai/webmcp/imperative-api).
