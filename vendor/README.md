# Dioxus Desktop 0.7.10

`dioxus-desktop` contains the published 0.7.10 renderer with the iOS dependency change from [Dioxus PR #5893](https://github.com/DioxusLabs/dioxus/pull/5893). The renderer uses Tao 0.37 on iOS for UIKit's scene lifecycle. Termwork declares its single-scene manifest in `Dioxus.toml`.

Remove the Cargo patch and this copy once the Dioxus 0.7 renderer ships the iOS fix.
