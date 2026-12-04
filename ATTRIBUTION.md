# Attribution

Assets in the Cutset source tree, with their authors, sources and licences. Each file listed here also has
a `<file>.attribution` sidecar with full details. The rules are in [clean-room.md](https://github.com/storytold/craft-contrib/blob/main/standards/clean-room.md): no Adobe
iconography, images or other Adobe assets; open licences only; every asset attributed.
`cargo xtask assets` checks that this index and the sidecars cover every asset in the repository.

## Asset files

| Asset | Author | Source | Licence |
|---|---|---|---|
| `crates/codecs/tests/fixtures/mjpeg-avi1-baseline.jpg` | libjpeg-turbo contributors | `testorig.jpg` from [libjpeg-turbo 3.0.0 testimages](https://github.com/libjpeg-turbo/libjpeg-turbo/tree/3.0.0/testimages) | IJG License (`README.ijg` in the source distribution) |
| `crates/codecs/tests/fixtures/mjpeg-cmyk.jpg` | craft-libs contributors | Original CMYK test fixture from [craft-libs prepress tests](https://github.com/storytold/craft-libs/tree/24a472717/crates/prepress/tests/fixtures) | MIT OR Apache-2.0 (craft-libs) |
| `crates/codecs/tests/fixtures/mjpeg-progressive-huffman.jpg` | libjpeg-turbo contributors; FilmCraft contributors | Derived from `testorig.jpg` in [libjpeg-turbo 3.0.0 testimages](https://github.com/libjpeg-turbo/libjpeg-turbo/tree/3.0.0/testimages), decoded by FFmpeg and re-encoded with libjpeg-turbo `cjpeg -progressive -quality 88` | IJG License (`README.ijg` in the source distribution) |
| `crates/ui-egui/src/i18n/sv.tsv` | FilmCraft contributors | Original work: clean-room Swedish interface translations | MIT OR Apache-2.0 |
| `crates/ui-egui/src/i18n/it.tsv` | FilmCraft contributors | Original work: clean-room Italian interface translations | MIT OR Apache-2.0 |
| `crates/ui-egui/src/i18n/tr.tsv` | FilmCraft contributors | Original work: clean-room Turkish interface translations | MIT OR Apache-2.0 |
| `crates/ui-egui/src/i18n/id.tsv` | FilmCraft contributors | Original work: clean-room Indonesian interface translations | MIT OR Apache-2.0 |
| `crates/ui-egui/src/i18n/ko.tsv` | FilmCraft contributors | Original work: clean-room Korean interface translations | MIT OR Apache-2.0 |
| `crates/ui-egui/src/i18n/cs.tsv` | FilmCraft contributors | Original work: AI-assisted Czech interface translations; not yet proofread by a native speaker | MIT OR Apache-2.0 |
| `crates/ui-egui/src/i18n/fr.tsv` | FilmCraft contributors | Original work: clean-room French interface translations | MIT OR Apache-2.0 |
| `crates/ui-egui/src/i18n/pl.tsv` | FilmCraft contributors | Original work: clean-room Polish interface translations | MIT OR Apache-2.0 |
| `crates/ui-egui/src/i18n/pt-br.tsv` | FilmCraft contributors | Original work: clean-room Brazilian Portuguese interface translations | MIT OR Apache-2.0 |
| `crates/ui-egui/src/i18n/bs.tsv` | FilmCraft contributors | Original work: AI-assisted clean-room Bosnian interface translations, not yet native-reviewed | MIT OR Apache-2.0 |
| `crates/ui-egui/src/i18n/ru.tsv` | FilmCraft contributors | Original work: clean-room Russian interface translation (full catalog) | MIT OR Apache-2.0 |
| `crates/ui-egui/src/i18n/uk.tsv` | FilmCraft contributors | Original work: clean-room Ukrainian interface translations | MIT OR Apache-2.0 |
| `assets/fonts/Inter-Regular.ttf` | The Inter Project Authors | https://github.com/rsms/inter | OFL-1.1 (`assets/fonts/OFL-Inter.txt`) |
| `assets/fonts/Inter-Medium.ttf` | The Inter Project Authors | https://github.com/rsms/inter | OFL-1.1 (`assets/fonts/OFL-Inter.txt`) |
| `assets/fonts/Inter-SemiBold.ttf` | The Inter Project Authors | https://github.com/rsms/inter | OFL-1.1 (`assets/fonts/OFL-Inter.txt`) |
| `assets/fonts/Inter-Bold.ttf` | The Inter Project Authors | https://github.com/rsms/inter | OFL-1.1 (`assets/fonts/OFL-Inter.txt`) |
| `assets/fonts/Inter-Italic.ttf` | The Inter Project Authors | https://github.com/rsms/inter | OFL-1.1 (`assets/fonts/OFL-Inter.txt`) |
| `assets/fonts/NotoSerif-Regular.ttf` | The Noto Project Authors | https://github.com/notofonts/latin-greek-cyrillic | OFL-1.1 (`assets/fonts/OFL-NotoSerif.txt`) |
| `assets/fonts/JetBrainsMono-Regular.ttf` | The JetBrains Mono Project Authors | https://github.com/JetBrains/JetBrainsMono | OFL-1.1 (`assets/fonts/OFL-JetBrainsMono.txt`) |
| `assets/app-icon/cutset-wordmark.svg` | Cutset contributors, with OpenAI ImageGen | Vector outlines traced from the original ImageGen wordmark selected for Cutset in 2026. | MIT OR Apache-2.0 |
| `assets/app-icon/cutset-wordmark.png` | Cutset contributors | Generated from assets/app-icon/cutset-wordmark.svg by packaging/icons.sh. | MIT OR Apache-2.0 |
| `assets/app-icon/filmcraft.svg` | Cutset contributors | Generated from assets/app-icon/cutset-wordmark.svg by packaging/icons.sh. | MIT OR Apache-2.0 |
| `packaging/macos/dmg/background.svg` | Cutset contributors | Cutset installer artwork from assets/app-icon/cutset-wordmark.svg with outlined Inter instructions (Inter Project Authors, OFL-1.1). | MIT OR Apache-2.0 |
| `packaging/macos/dmg/background.tiff` | Cutset contributors | Rendered from packaging/macos/dmg/background.svg by packaging/macos/dmg/generate.py. | MIT OR Apache-2.0 |
| `assets/app-icon/filmcraft-small.svg` | Cutset contributors | Generated from assets/app-icon/cutset-wordmark.svg by packaging/icons.sh. | MIT OR Apache-2.0 |
| `assets/app-icon/filmcraft-1024.png` | Cutset contributors | Generated from assets/app-icon/cutset-wordmark.svg by packaging/icons.sh. | MIT OR Apache-2.0 |
| `assets/app-icon/filmcraft-macos-512.png` | Cutset contributors | Generated from assets/app-icon/cutset-wordmark.svg by packaging/icons.sh. | MIT OR Apache-2.0 |
| `assets/app-icon/filmcraft.icns` | Cutset contributors | Generated from assets/app-icon/cutset-wordmark.svg by packaging/icons.sh. | MIT OR Apache-2.0 |
| `assets/app-icon/filmcraft.ico` | Cutset contributors | Generated from assets/app-icon/cutset-wordmark.svg by packaging/icons.sh. | MIT OR Apache-2.0 |
| `assets/app-icon/filmcraft-nightly.png` | Cutset contributors | Generated from assets/app-icon/cutset-wordmark.svg by packaging/icons.sh. | MIT OR Apache-2.0 |
| `assets/app-icon/filmcraft-nightly-1024.png` | Cutset contributors | Generated from assets/app-icon/cutset-wordmark.svg by packaging/icons.sh. | MIT OR Apache-2.0 |
| `assets/app-icon/filmcraft-nightly.ico` | Cutset contributors | Generated from assets/app-icon/cutset-wordmark.svg by packaging/icons.sh. | MIT OR Apache-2.0 |
| `assets/app-icon/filmcraft-nightly.icns` | Cutset contributors | Generated from assets/app-icon/cutset-wordmark.svg by packaging/icons.sh. | MIT OR Apache-2.0 |
| `assets/app-icon/filmcraft-nightly-macos-512.png` | Cutset contributors | Generated from assets/app-icon/cutset-wordmark.svg by packaging/icons.sh. | MIT OR Apache-2.0 |
| `assets/app-icon/hicolor/16x16/apps/ai.storyteller.filmcraft.png` | Cutset contributors | Generated from assets/app-icon/cutset-wordmark.svg by packaging/icons.sh. | MIT OR Apache-2.0 |
| `assets/app-icon/hicolor/24x24/apps/ai.storyteller.filmcraft.png` | Cutset contributors | Generated from assets/app-icon/cutset-wordmark.svg by packaging/icons.sh. | MIT OR Apache-2.0 |
| `assets/app-icon/hicolor/32x32/apps/ai.storyteller.filmcraft.png` | Cutset contributors | Generated from assets/app-icon/cutset-wordmark.svg by packaging/icons.sh. | MIT OR Apache-2.0 |
| `assets/app-icon/hicolor/48x48/apps/ai.storyteller.filmcraft.png` | Cutset contributors | Generated from assets/app-icon/cutset-wordmark.svg by packaging/icons.sh. | MIT OR Apache-2.0 |
| `assets/app-icon/hicolor/64x64/apps/ai.storyteller.filmcraft.png` | Cutset contributors | Generated from assets/app-icon/cutset-wordmark.svg by packaging/icons.sh. | MIT OR Apache-2.0 |
| `assets/app-icon/hicolor/128x128/apps/ai.storyteller.filmcraft.png` | Cutset contributors | Generated from assets/app-icon/cutset-wordmark.svg by packaging/icons.sh. | MIT OR Apache-2.0 |
| `assets/app-icon/hicolor/256x256/apps/ai.storyteller.filmcraft.png` | Cutset contributors | Generated from assets/app-icon/cutset-wordmark.svg by packaging/icons.sh. | MIT OR Apache-2.0 |
| `assets/app-icon/hicolor/512x512/apps/ai.storyteller.filmcraft.png` | Cutset contributors | Generated from assets/app-icon/cutset-wordmark.svg by packaging/icons.sh. | MIT OR Apache-2.0 |
| `assets/app-icon/hicolor/scalable/apps/ai.storyteller.filmcraft.svg` | Cutset contributors | Generated from assets/app-icon/cutset-wordmark.svg by packaging/icons.sh. | MIT OR Apache-2.0 |
| `docs/development/images/cutset-logo-studies.png` | Cutset contributors, with OpenAI ImageGen | Original text-to-image design study for the documentation. | MIT OR Apache-2.0 |
| `docs/architecture/images/home-proposal-returning.png` | Cutset contributors | Rendered with headless Chrome from an original HTML mockup by the Cutset contributors; shows the Cutset wordmark and a frame of the synthetic pilot project. Text set in M PLUS Rounded 1c, BIZ UDPGothic, Inter and JetBrains Mono (SIL OFL 1.1). | MIT OR Apache-2.0 |
| `docs/architecture/images/home-proposal-first-run.png` | Cutset contributors | Rendered with headless Chrome from an original HTML mockup by the Cutset contributors; shows the Cutset wordmark. Text set in M PLUS Rounded 1c, BIZ UDPGothic, Inter and JetBrains Mono (SIL OFL 1.1). | MIT OR Apache-2.0 |
| `docs/architecture/images/home-recent.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the synthetic 64-second pilot project; downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/home-first-run.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) on a fresh data directory; downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/editor-before-simple.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the synthetic 64-second pilot project; downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/editor-after-simple.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the synthetic 64-second pilot project; downscaled with sips. | MIT OR Apache-2.0 |
| `docs/manual/images/first-edit-timeline.png` | Cutset contributors | Screenshot of the Cutset 0.21.0 desktop app with its built-in demo footage; cropped and scaled. | MIT OR Apache-2.0 |
| `docs/manual/images/first-edit-export-range.png` | Cutset contributors | Screenshot of the Cutset 0.21.0 desktop app with its built-in demo footage; cropped and scaled. | MIT OR Apache-2.0 |
| `docs/architecture/images/editor-audit-wave2.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the built-in demo project; downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/help-command-center.svg` | Cutset contributors | Hand-written SVG mock-up for docs/architecture/first-use-help.md. | MIT OR Apache-2.0 |
| `docs/architecture/images/help-unified-search.svg` | Cutset contributors | Hand-written SVG mock-up for docs/architecture/first-use-help.md. | MIT OR Apache-2.0 |
| `docs/architecture/images/help-panel-tour.svg` | Cutset contributors | Hand-written SVG mock-up for docs/architecture/first-use-help.md. | MIT OR Apache-2.0 |
| `docs/architecture/images/home-open-elsewhere.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with projects made from the built-in demo project; cropped and downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/home-opening.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with projects made from the built-in demo project; cropped and downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/timeline-fit-before.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the built-in demo project; downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/timeline-fit-after.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the built-in demo project; downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/timeline-fit-pilot-before.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the synthetic 64-second pilot project; downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/timeline-fit-pilot-after.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the synthetic 64-second pilot project; downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/title-tab-before.png` | Cutset contributors | Rendered by the Cutset UI test harness (FILMCRAFT_UI_SHOTS) with the built-in demo project; downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/title-tab-after.png` | Cutset contributors | Rendered by the Cutset UI test harness (FILMCRAFT_UI_SHOTS) with the built-in demo project; downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/properties-none-before.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the built-in demo project; downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/properties-none-after.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the built-in demo project; downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/effect-controls-before.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the synthetic 64-second pilot project; downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/effect-controls-after.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the synthetic 64-second pilot project; downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/home-cannot-open-before.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the synthetic demo project; downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/home-cannot-open-after.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the synthetic demo project; downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/home-recovery-versions.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the synthetic demo project; downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/handoff-export-before.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the synthetic demo project; downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/handoff-export-after.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the synthetic demo project; downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/audio-finishing-before.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the synthetic demo project; downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/audio-finishing-after.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the synthetic demo project; downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/home-damaged-before.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the built-in demo project; cropped and downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/home-damaged-after.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the built-in demo project; cropped and downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/panel-rail-before.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the built-in demo project; cropped and downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/panel-rail-after.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the built-in demo project; cropped and downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/panel-rail-open.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the built-in demo project; cropped and downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/status-bar-before.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the built-in demo project; cropped with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/status-bar-after.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the built-in demo project; cropped with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/key-sheet-filtered.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the built-in demo project; downscaled with sips. | MIT OR Apache-2.0 |
| `docs/architecture/images/key-sheet-open.png` | Cutset contributors | Screenshot of a Cutset debug build (ui.screenshot) with the built-in demo project; downscaled with sips. | MIT OR Apache-2.0 |


| `docs/architecture/images/status-bar-tool-key.png` | Cutset contributors | Rendered by the Cutset UI test harness (FILMCRAFT_UI_SHOTS) with the built-in demo project; cropped to the status bar. | MIT OR Apache-2.0 |
| `docs/architecture/images/status-bar-text-edit.png` | Cutset contributors | Rendered by the Cutset UI test harness (FILMCRAFT_UI_SHOTS) with the built-in demo project; cropped to the status bar. | MIT OR Apache-2.0 |
| `apps/filmcraft-web/web/favicon.png` | Cutset contributors | Generated from assets/app-icon/cutset-wordmark.svg by packaging/icons.sh. | MIT OR Apache-2.0 |

## Golden test images

Reference frames for the renderer golden tests (`crates/golden`), rendered by FilmCraft itself from
procedural demo footage (`crates/media/src/generators.rs`); no external media. Regenerate with
`FILMCRAFT_BLESS=1 cargo test -p filmcraft-golden`.

| Asset | Author | Source | Licence |
|---|---|---|---|
| `crates/golden/goldens/blend_modes.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `blend_modes`) from procedurally generated media | MIT OR Apache-2.0 |
| `crates/golden/goldens/crop.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `crop`) from procedurally generated media | MIT OR Apache-2.0 |
| `crates/golden/goldens/gaussian_blur.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `gaussian_blur`) from procedurally generated media | MIT OR Apache-2.0 |
| `crates/golden/goldens/graphic_shapes.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `graphic_shapes`) from procedurally generated media and bundled OFL fonts | MIT OR Apache-2.0 |
| `crates/golden/goldens/graphic_template.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `graphic_template`; a built-in FilmCraft graphics template) from procedurally generated media and bundled OFL fonts | MIT OR Apache-2.0 |
| `crates/golden/goldens/graphic_rich_text.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `graphic_rich_text`) from procedurally generated media and bundled OFL fonts | MIT OR Apache-2.0 |
| `crates/golden/goldens/log_to_rec709.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `log_to_rec709`) from procedurally generated media re-encoded as S-Log3 | MIT OR Apache-2.0 |
| `crates/golden/goldens/hdr_tone_map.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `hdr_tone_map`) from procedurally generated media re-encoded as Rec. 2100 PQ | MIT OR Apache-2.0 |
| `crates/golden/goldens/graphic_title.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `graphic_title`) from procedurally generated media and bundled OFL fonts | MIT OR Apache-2.0 |
| `crates/golden/goldens/lumetri_basic.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `lumetri_basic`) from procedurally generated media | MIT OR Apache-2.0 |
| `crates/golden/goldens/lumetri_hdr_pq.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `lumetri_hdr_pq`) from procedurally generated media re-encoded as Rec. 2100 PQ | MIT OR Apache-2.0 |
| `crates/golden/goldens/lumetri_presets_grid.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, `lumetri_presets_grid`): FilmCraft's own Color Grading presets on its procedural preview picture | MIT OR Apache-2.0 |
| `crates/golden/goldens/text_burnin.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `text_burnin`) from procedurally generated media | MIT OR Apache-2.0 |
| `crates/golden/goldens/transform_opacity.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `transform_opacity`) from procedurally generated media | MIT OR Apache-2.0 |
| `crates/golden/goldens/transition_cross_dissolve.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `transition_cross_dissolve`) from procedurally generated media | MIT OR Apache-2.0 |
| `crates/golden/goldens/transition_dip_to_black.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `transition_dip_to_black`) from procedurally generated media | MIT OR Apache-2.0 |
| `crates/golden/goldens/transition_wipe.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `transition_wipe`) from procedurally generated media | MIT OR Apache-2.0 |
| `crates/golden/goldens/mask_blur.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `mask_blur`) from procedurally generated media | MIT OR Apache-2.0 |
| `crates/golden/goldens/mask_color.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `mask_color`) from procedurally generated media | MIT OR Apache-2.0 |
| `crates/golden/goldens/mask_inverted.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `mask_inverted`) from procedurally generated media | MIT OR Apache-2.0 |
| `crates/golden/goldens/mask_opacity.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `mask_opacity`) from procedurally generated media | MIT OR Apache-2.0 |
| `crates/golden/goldens/vfx_distort.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `vfx_distort`) from procedurally generated media | MIT OR Apache-2.0 |
| `crates/golden/goldens/vfx_ultra_key.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `vfx_ultra_key`) from procedurally generated media | MIT OR Apache-2.0 |
| `crates/golden/goldens/vfx_glows.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `vfx_glows`) from procedurally generated media | MIT OR Apache-2.0 |
| `crates/golden/goldens/vfx_spacer_stroke_shadow.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `vfx_spacer_stroke_shadow`) from procedurally generated media | MIT OR Apache-2.0 |
| `crates/golden/goldens/vfx_vr_rotate.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `vfx_vr_rotate`) from procedurally generated media | MIT OR Apache-2.0 |
| `crates/golden/goldens/vfx_stylize.png` | FilmCraft contributors | Original work: golden reference rendered by FilmCraft (crates/golden/tests/golden.rs, scene `vfx_stylize`) from procedurally generated media | MIT OR Apache-2.0 |

## Third-party media in upstream historical screenshots

The upstream FilmCraft README used frames from the following works. Their original credits are retained here.

| Work | Author | Status | Source |
|---|---|---|---|
| Night of the Living Dead (1968) | George A. Romero / Image Ten | US public domain (no copyright notice) | https://archive.org/details/night-of-the-living-dead-1968-english |
| Carnival of Souls (1962) | Herk Harvey / Harcourt Productions | US public domain | https://archive.org/details/CarnivalOfSoulsVideoQualityUpgrade |
| Charade (1963) | Stanley Donen / Universal | US public domain (defective notice) | https://archive.org/details/charade-1963-cary-grant-audrey-hepburn-comedy-mystery-romance-thriller-full-movie |
| Earth Views from the ISS (NHQ_2020_1221) | NASA | US Government work, public domain (no NASA endorsement implied) | https://images.nasa.gov/details/NHQ_2020_1221_Earth%20Views |
| Chopin: Nocturne Op. 48 No. 1, Ballade No. 1 | Musopen | CC0-1.0 | https://archive.org/details/musopen-chopin |

## Assets drawn or generated in code

These are original work by FilmCraft contributors under the project licence (MIT OR Apache-2.0). None
is traced or derived from Adobe artwork.

| Asset | Where |
|---|---|
| UI icons (tools, transport, panels, header) | `crates/ui-egui/src/icons.rs` and `crates/ui-egui/src/icons/panels.rs`: vector paths on a 16×16 grid |
| Script window marks, candle outlines, off-screen notation, and thumbnail frames | `crates/ui-egui/src/panels/script/canvas.rs`: original generic vector shapes drawn with the egui painter |
| Source and Program range braces and trim hover cues | `crates/ui-egui/src/panels/monitor.rs` and `source_range.rs`: original generic vector shapes by FilmCraft contributors, MIT OR Apache-2.0; no third-party artwork |
| Align / distribute / paragraph-alignment glyphs in the graphics panel | `crates/ui-egui/src/panels/graphics.rs` (`align_glyph`): bars and lines drawn with the egui painter |
| Demo footage (ocean sunset, aurora, city night, dunes, forest, plasma), bars and tone, counting leader, colour matte | `crates/media/src/generators.rs` |
| Built-in graphics templates (Lower Third – Slab / Rule, Ticker – Crawl, Title – Centered / Boxed, End Credits – Roll, Callout – Pointer / Tag) and their placeholder text | `crates/project/src/gtemplate.rs` (`builtin_templates`): original designs defined in code with the bundled Inter font; thumbnails are rendered at runtime, no template, image or font files |
| Color Grading "Look" presets (Teal & Orange, Warm Film, …) | `crates/render/src/effects.rs` (`apply_look`): procedural colour transforms, not LUT files |
| Color Grading Presets (Effects panel: Cinematic, Film Emulation, Monochrome, Technical) and their preview picture | `crates/render/src/lumetri_presets.rs`: Color Grading parameter values chosen by contributors, descriptive names, and a procedural preview picture (dusk sky, ridges, lake, grey ramp, colour chips) |
| Colour palette and layout metrics | `crates/ui-egui/src/theme.rs`: colour values and sizes only; no artwork |

## Optional build input: craft-fonts

These fonts are **not files in this repository**. Builds made with the optional build input
`CRAFT_FONTS_DIR` (all official releases; see [docs/development/rust.md](docs/development/rust.md#building-with-craft-fonts))
embed them from [storytold/craft-fonts](https://github.com/storytold/craft-fonts), where each file,
its author, pinned upstream source and licence text are listed in its
[ATTRIBUTION.md](https://github.com/storytold/craft-fonts/blob/main/ATTRIBUTION.md). Release packages
carry each font's licence as `OFL-<family>.txt`.

| Font | Use in FilmCraft | Licence |
|---|---|---|
| BIZ UDPGothic Regular, Bold (Morisawa) | Japanese UI text; Japanese fallback for sans titles (the web build embeds only Regular) | OFL-1.1 |
| Shippori Mincho Regular (FONTDASU) | Japanese fallback for serif titles (native builds) | OFL-1.1 |
| BIZ UDMincho Regular (Morisawa) | Japanese fallback for serif titles (native builds) | OFL-1.1 |
| Noto Sans CJK SC Regular (Google, Adobe) | Chinese UI text and media names; Chinese fallback for titles (native builds) | OFL-1.1 |
| Noto Sans Arabic Regular (Google) | Arabic UI text; Arabic fallback for titles (native builds) | OFL-1.1 |
| Noto Sans Thai Regular (Google) | Thai fallback for titles (native builds) | OFL-1.1 |
| Noto Sans Georgian Regular (Google) | Georgian fallback for titles (native builds) | OFL-1.1 |

## Upstream trademark notice

Cutset is based on FilmCraft by the ArtCraft Team. The upstream terms are preserved in
[LICENSE-brand.txt](docs/brand/LICENSE-brand.txt).

## Third-party source code

Source files that are transcribed from third-party code rather than written from scratch. Each keeps
the original copyright and permission notice in its header.

| File | Author | Source | Licence |
|---|---|---|---|
| `crates/platform/src/amf/ffi.rs` | Advanced Micro Devices, Inc. (AMF SDK headers); FilmCraft contributors (Rust transcription) | Vtables (`AMFFactory`, `AMFContext`, `AMFComponent`, `AMFSurface`, `AMFPlane`, `AMFBuffer`), `AMFVariantStruct`, `AMFHDRMetadata`, component ids, result / memory / surface / variant codes and the colour-profile, primaries, transfer and output-type constants, transcribed from `amf/public/include` of the AMF SDK v1.5.3 (https://github.com/GPUOpen-LibrariesAndSDKs/AMF, commit 57ee0cfb0e1a); property names in `amf/session.rs` come from the same headers | MIT (Copyright (c) 2018-2026 Advanced Micro Devices, Inc.; notice kept in the file header) |
| `crates/platform/src/nvenc/ffi.rs` | NVIDIA Corporation (`nvEncodeAPI.h`); FilmCraft contributors (Rust transcription) | Structures (including `NV_ENC_CONFIG_HEVC` and its bit-field masks, `NV_ENC_CONFIG_AV1` and its bit-field masks, `NV_ENC_PIC_PARAMS_HEVC`, `NV_ENC_SEI_PAYLOAD`, `NV_ENC_TIME_CODE`), function table, codec / profile GUIDs (H.264, HEVC Main, HEVC Main 10, `NV_ENC_CODEC_AV1_GUID`, `NV_ENC_AV1_PROFILE_MAIN_GUID`) and constants (`NV_ENC_LEVEL_HEVC_*`, tier, CU size, `NV_ENC_BUFFER_FORMAT_YUV420_10BIT`, `NV_ENC_CAPS_SUPPORT_10BIT_ENCODE`, `NV_ENC_CAPS_SUPPORT_LOOKAHEAD`, BT.2020 / PQ / HLG VUI codes) transcribed from `nvEncodeAPI.h`, NVIDIA Video Codec SDK, API 12.1 (https://developer.nvidia.com/video-codec-sdk) | MIT (Copyright (c) 2010-2023 NVIDIA Corporation; notice kept in the file header) |

## Downloaded at runtime

These files are never in the repository or the app bundle. FilmCraft downloads them into the
per-user data directory (`<data dir>/models/<id>/`) only after the user confirms a dialog that shows
the size, the source URL and the licence. Every file is pinned to a revision and checked against its
SHA-256 (`crates/speech/src/models.rs`, `docs/reference/filmcraft/transcripts.md`).

| Asset | Author | Source | Licence |
|---|---|---|---|
| Whisper tiny / base / small speech-recognition weights (`model.safetensors`, `config.json`, `generation_config.json`, `tokenizer.json`) | OpenAI | `https://huggingface.co/openai/whisper-{tiny,base,small}` (revisions `169d4a43…`, `e37978b9…`, `973afd24…`); weights released with `https://github.com/openai/whisper` | MIT (weights and code, github.com/openai/whisper); the Hugging Face conversion is labelled Apache-2.0 |

## egui dependency fonts

| Asset | Author | Source | Licence | Use |
|---|---|---|---|---|
| `epaint_default_fonts::EGUI_ICONS`, `epaint_default_fonts::EMOJI_ICON` (dependency font inputs) | John Slegers | [egui 6d518fc7](https://github.com/storytold/egui/tree/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts), [emoji-icon-font](https://github.com/jslegers/emoji-icon-font) | MIT (Copyright (c) 2014 John Slegers; full upstream text in `NOTICE`) | egui-icons.ttf is the five-glyph subset, included by default_fonts independently of monochrome_emoji_fonts; emoji-icon-font.ttf is the full monochrome fallback. Dependency assets unmodified here; no font file copied into this repository. |
| `epaint_default_fonts::UBUNTU_LIGHT` (dependency font input) | Canonical Ltd. | [egui 6d518fc7](https://github.com/storytold/egui/tree/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts) | Ubuntu Font Licence 1.0 (Copyright 2011 Canonical Ltd.; full upstream text in `NOTICE`) | Ubuntu-Light.ttf is egui's default proportional fallback, included by `default_fonts`; `system_fonts` is not enabled. Dependency asset unmodified here; no font file copied into this repository. |
| `epaint_default_fonts::NOTO_EMOJI_REGULAR` (dependency font input) | The Noto Project Authors (Google) | [egui 6d518fc7](https://github.com/storytold/egui/tree/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts), [Noto Emoji](https://fonts.google.com/noto/specimen/Noto+Emoji) | OFL-1.1 (Copyright 2013 Google Inc.; full upstream text in `NOTICE`) | NotoEmoji-Regular.ttf is the monochrome emoji fallback, included because the workspace enables `monochrome_emoji_fonts`. Dependency asset unmodified here; no font file copied into this repository. |
| `epaint_default_fonts::HACK_REGULAR` (dependency font input) | Source Foundry Authors; Bitstream Inc.; DejaVu contributors | [egui 6d518fc7](https://github.com/storytold/egui/tree/6d518fc799681571963842f95b55a6b68431b15a/crates/epaint_default_fonts/fonts), [Hack](https://github.com/source-foundry/Hack) | MIT (Copyright (c) 2018 Source Foundry Authors) and the Bitstream Vera License (Copyright (c) 2003 Bitstream, Inc.); the DejaVu work is public domain; full upstream notices in `NOTICE` | Hack-Regular.ttf is egui's default monospace fallback, included by `default_fonts`. Dependency asset unmodified here; no font file copied into this repository. |
