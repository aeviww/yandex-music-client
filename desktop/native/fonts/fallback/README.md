# Bundled language fallbacks

These static fonts are derived from Noto, under the [SIL Open Font License 1.1](OFL.txt).
They are only used when the selected UI font and prior fallback faces do not cover a character.
The CJK font uses Japanese default outlines and also covers Hangul, simplified and traditional Han.
These fonts supply glyphs; they do not add bidirectional text or OpenType shaping to egui.

| Bundled font | Upstream source | Unicode mappings | Bundled SHA-256 |
| --- | --- | ---: | --- |
| `cjk.otf` | [Japanese / CJK](https://github.com/notofonts/noto-cjk/tree/523d033d6cb47f4a80c58a35753646f5c3608a78/Sans/OTF/Japanese) | 44810 | `41d9bee669ec15e7be804e2e0db2695f7990ce1d528ab42cf214553e86514fae` |
| `latin-greek-cyrillic.ttf` | [Latin, Greek and Cyrillic](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/notosans) | 3094 | `dd6f013ed1daf24d5baf319f7bf3e5902298bc45de566aca6f20c21b575b157b` |
| `arabic.ttf` | [Arabic](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/notosansarabic) | 1561 | `a4ad500a6013c230c55ac0e3f8336f2e2c6ddbe856283d14a67380a180b9b0f9` |
| `armenian.ttf` | [Armenian](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/notosansarmenian) | 430 | `6ac50500abe8e7cd6726c195bc1a7fe095f3687fd9710634aa4a9a3f1ca15980` |
| `bengali.ttf` | [Bengali](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/notosansbengali) | 444 | `6f233dcdabcb0a226e59f0e484c916cfcf732172ba79071537b710d7378564c6` |
| `devanagari.ttf` | [Devanagari](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/notosansdevanagari) | 551 | `b89654e47dc4d758af152c9d4ff56564a89c66bcd66c7fed7511de69da78748d` |
| `ethiopic.ttf` | [Ethiopic](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/notosansethiopic) | 860 | `ba8e1da3900f5ac40828377ad77019a40412dc8ad8d7a75b60c1da8dbaaf9415` |
| `georgian.ttf` | [Georgian](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/notosansgeorgian) | 509 | `9ba7217473cab16296398b38271345ab624333c4c3659af5a96ba6e23e0dfe1f` |
| `hebrew.ttf` | [Hebrew](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/notosanshebrew) | 464 | `629858b15c1fe45d84b90bbc8c0c79679aee9922bcfbc2108b8eb6aea4c148ce` |
| `khmer.ttf` | [Khmer](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/notosanskhmer) | 483 | `bdb79537d3a9a837aad7d7ec079f90b9fe66423629ad4a6410b6130d8bb52132` |
| `lao.ttf` | [Lao](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/notosanslao) | 421 | `617b0e7afd2e006925ce15c2b471a4a78dd4cf6a609c7d13bc24a927ac5f1e41` |
| `myanmar.ttf` | [Myanmar](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/notosansmyanmar) | 564 | `34bb1aed68873dedb41d11af9212c0b62c192ec5da409b82bc30c2f2a3315dea` |
| `tamil.ttf` | [Tamil](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/notosanstamil) | 428 | `bcac7667a0063514ae37ba55a63a25a6c75390fcd2a17fd973839270fe573baf` |
| `thai.ttf` | [Thai](https://github.com/google/fonts/tree/d50d12f162efc7bde4ce60f64b03949c56c9f317/ofl/notosansthai) | 426 | `a219ad04623acb9f78e4ddc98f802c410907559b53cdf4b755e4fe7edcb124d0` |

The CJK source is `NotoSansCJKjp-Regular.otf` (Sans2.004). FontTools removes Japanese/CJK
alternate layout glyphs and retains all 44,810 mappings from the source primary Unicode cmap.
The source variable TTFs are pinned to their default axes and saved as static faces.
The derived faces are renamed and retain copyright and license metadata.

The original CJK license is [here](https://github.com/notofonts/noto-cjk/blob/523d033d6cb47f4a80c58a35753646f5c3608a78/LICENSE).

Release packaging includes the notice in the Linux archive and macOS application
bundle/disk image and as the accompanying `mashiro-fonts-OFL.txt` download alongside
the Windows executable. The license and copyright fields in each font's name
table are preserved.
