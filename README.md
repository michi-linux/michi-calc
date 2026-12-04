<p align="center"><img src="assets/logo.svg" alt="michi-calc" width="128"></p>

# michi-calc

A desktop calculator for Linux, written in Rust with [Iced](https://iced.rs). Its functions and key layout follow
the calculator that shipped with Windows XP, Standard and Scientific, in a modern interface themed with Michi
Carbonfox by default.

It is made for [Michi Linux](https://github.com/michilinux). Linux is the target; Windows and macOS may follow, and
nothing in the calculation engine depends on the platform.

<p align="center">
  <img src="docs/screenshots/standard.png" alt="Standard mode" width="260">
  <img src="docs/screenshots/scientific.png" alt="Scientific mode" width="520">
</p>

## Features

- Standard has the XP key set: memory (MC, MR, MS, M+), `%`, square root and `1/x`. Operations chain left to right,
  as they did in XP, and `=` repeats the last operation.
- Scientific has XP's grid of keys:
  - Operator precedence and parentheses.
  - Trigonometry in degrees, radians or grads, with Inv (inverse) and Hyp (hyperbolic).
  - `ln`, `log`, `x^y`, `x²`, `x³`, `n!`, `π`, `Exp`, `F-E`, `dms` and `Int`.
  - Hex, Dec, Oct and Bin with `Mod`, `And`, `Or`, `Xor`, `Lsh` and `Not`, on 64-bit integers.
  - Statistics: `Sta`, `Dat`, `Ave`, `Sum` and `s`, with the Inv forms.
- One icon button switches between Standard and Scientific; there is no menu bar.
- Copy and paste with `Ctrl+C` and `Ctrl+V`, and the whole calculator from the keyboard.
- Themes in TOML files, in the same format as [sysnyan](https://github.com/michilinux/sysnyan).

Numbers are `f64`, shown with 15 significant digits, so `0.1 + 0.2` reads `0.3`. There is no arbitrary-precision
arithmetic, which XP had.

## Install

Each [release](https://github.com/michilinux/michi-calc/releases) has these files, with `X.Y.Z` the version:

| File | For |
| --- | --- |
| `michi-calc_X.Y.Z-1_amd64.deb` | Debian and Ubuntu: `sudo apt install ./michi-calc_X.Y.Z-1_amd64.deb` |
| `michi-calc-X.Y.Z-1.x86_64.rpm` | Fedora: `sudo dnf install ./michi-calc-X.Y.Z-1.x86_64.rpm` |
| `michi-calc-X.Y.Z-x86_64.AppImage` | anywhere: make it executable and run it |
| `michi-calc-X.Y.Z-x86_64.tar.gz` | the install tree, to unpack into `/usr` or `/usr/local` |

`SHA256SUMS` lists the checksum of each file. The packages are not signed. The window system libraries and
fontconfig come from the system; the AppImage does not bundle them. An AppImage needs `libfuse2` to run; without it,
start it with `--appimage-extract-and-run`.

## Build and run

You need Rust 1.88 or newer (edition 2024 with let-chains), [`just`](https://github.com/casey/just), and a Wayland
or X11 session. It draws on the CPU (Iced's `tiny-skia` renderer), so it needs no GPU libraries.

```sh
just run              # build in release mode and start it
just dev              # debug build
just test             # run the tests
just check            # formatting, clippy with warnings as errors, and the tests
just install          # install under ~/.local: binary, desktop entry and icon
just release X.Y.Z    # check, bump the version, tag it and push; GitHub builds and publishes the release
```

## Window

The window has no system title bar. Its top row is its own: the mode button, an empty area that drags the window,
and a close button.

Each mode has its own window size and minimum, and the window asks for the one that fits when you switch modes. The
compositor has the last word. A tiling layout sizes windows itself, and some compositors mark floating windows as
tiled too (Umbriel does), so the window can keep its size when you switch modes and the Scientific keys look
cramped; resize it by hand. Other compositors have not been tested.

## Keyboard

Every key can be pressed from the keyboard. The map is XP's, with `Ctrl` shortcuts for the rest.

| Key | Does |
| --- | --- |
| `0`–`9`, `.` or `,` | digits and the decimal point |
| `A`–`F` | hex digits (Hex only) |
| `+` `-` `*` `/` `%` | operators |
| `Enter` or `=` | equals |
| `Backspace`, `Delete`, `Esc` | Backspace, CE, C |
| `F9` | ± |
| `@`, `r` | √, 1/x |
| `Ctrl+L` `Ctrl+R` `Ctrl+M` `Ctrl+P` | MC, MR, MS, M+ |
| `Ctrl+C` / `Ctrl+V` | copy the display / paste a number |
| `Ctrl+1` / `Ctrl+2` | Standard / Scientific |
| `Ctrl+Q` or `Ctrl+W` | close the window (the window also has its own close button) |

In Scientific mode:

| Key | Does |
| --- | --- |
| `(` `)` | parentheses |
| `s` `o` `t` | sin, cos, tan |
| `n` `l` | ln, log |
| `y` `q` `#` `!` | x^y, x², x³, n! |
| `p` `x` `m` `v` | π, Exp, dms, F-E |
| `i` `h` | Inv, Hyp |
| `:` `&` `\|` `^` `~` `<` `;` | Mod, And, Or, Xor, Not, Lsh, Int |
| `F5` `F6` `F7` `F8` | Hex, Dec, Oct, Bin |
| `F2` `F3` `F4` | Degrees, Radians, Grads |
| `Ctrl+S` `Ctrl+D` | Sta, Dat |
| `Ctrl+A` `Ctrl+T` `Ctrl+U` | Ave, Sum, s |

## Configuration

Settings live in `$XDG_CONFIG_HOME/michi-calc/config.toml` (`~/.config/michi-calc/config.toml` by default). Every
key is optional:

```toml
theme = "Michi Carbonfox"   # a built-in theme, or the name of a file in themes/
mode = "standard"           # "standard" or "scientific"
digit_grouping = true       # 1,234,567 or 1234567
angle_unit = "degrees"      # "degrees", "radians" or "grads"
```

A missing file means the defaults. So does a file that cannot be read, a value that is not allowed or a key the
calculator does not know; the window then shows why. The calculator always starts.

### Themes

Every `.toml` file in `~/.config/michi-calc/themes/` is a theme, chosen by its `name`:

```toml
name = "Mine"
mode = "dark"

[colors]
window = "#161616"
accent = "#FF9F43"
```

Colours are `#RRGGBB` or `#RRGGBBAA`. A theme gives only the tokens it wants to change; the others keep Michi
Carbonfox's values. The interface uses `window`, `panel`, `card`, `card_hover`, `hairline`, `text`, `text_secondary`,
`text_tertiary`, `accent`, `on_accent` and `red`. A theme file named like a built-in theme replaces it. Changing the
theme takes effect when the calculator is restarted.

The built-in theme is in [`src/themes/michi-carbonfox.toml`](src/themes/michi-carbonfox.toml).

## Status

Early. The calculation engine, the keyboard map, the themes and the settings have unit tests; the interface is
checked by running it, on Umbriel. Other compositors and desktops are untested, and the `.deb` has not been
installed on Debian or Ubuntu.

## License

MIT, see `LICENSE`.
