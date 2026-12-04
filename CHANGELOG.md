# Changelog

## Unreleased

- **Standard and Scientific modes**, following the Windows XP calculator: memory, percent, square root and
  reciprocal; precedence and parentheses; trigonometry in degrees, radians and grads with Inv and Hyp; logarithms,
  powers, factorial, `π`, `Exp`, `F-E`, `dms` and `Int`; Hex, Dec, Oct and Bin with logic operators on 64-bit
  integers; and statistics.
- **Interface:** a modern layout with a visible mode selector, drawn from theme tokens. Each mode has its own
  window size and minimum; the compositor has the last word, and a tiling one sizes the window itself.
- **Themes:** Michi Carbonfox is built in; other themes are TOML files in `~/.config/michi-calc/themes/`, in
  sysnyan's format.
- **Settings:** `~/.config/michi-calc/config.toml` sets the theme, the starting mode, digit grouping and the angle
  unit. A bad file gives the defaults and a warning in the window.
- **Keyboard and clipboard:** every key works from the keyboard, and `Ctrl+C` / `Ctrl+V` copy and paste the display.
- **Toolkit:** Iced with its software renderer, which takes about a fifth of the memory of the first version
  (24 MB resident against 100 MB) because it loads no GPU drivers. The window draws its own close button and drag
  area.
- **Packaging:** the application id is `io.github.michilinux.MichiCalc`. A release publishes a tarball, a `.deb`, an
  `.rpm` and an AppImage, with their checksums. `just install` installs under `~/.local`, and
  `just release` tags a version.
