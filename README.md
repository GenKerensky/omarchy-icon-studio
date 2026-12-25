# Omarchy icon studio

Tools for drawing Omarchy `.svg.tpl` app icons in a normal vector editor.

An icon template colors its shapes with roles (`{{ icon_main }}`, `{{ icon_shadow }}`, …) that
each theme fills in. You draw in the **Design colors**: Tokyo Night's role colors, each one unique,
so the finished SVG converts back into placeholders exactly.

| Role | Design color | | Role | Design color |
|---|---|---|---|---|
| icon_main | `#7aa2f7` | | icon_ink | `#565f89` |
| icon_main_end | `#8faef6` | | icon_shadow | `#0e0e14` |
| icon_mark | `#bb9af7` | | icon_contrast | `#0e0e15` |
| icon_paper | `#c0caf5` | | icon_red | `#f7768e` |
| icon_body | `#1a1b26` | | icon_orange | `#eb927b` |
| icon_edge | `#414868` | | | |

`./install.sh` links `omarchy-icon-tpl` into `~/.local/bin` and installs the Inkscape palette.

## VectorCraft

1. Build the panel (`vectorcraft-panel/build.sh`), or use the `omarchy-icon-colors.wasm` already
   built. In VectorCraft, File › Open the `.wasm` and approve its permissions. Then open
   **Window › Plug-ins › Omarchy Icon Colors**.
2. New document, 512 × 512 px. Click **Add Role Swatches**: the Swatches panel gets a global swatch
   for each role in the group "Omarchy icon roles". Draw with them, gradient stops included.
3. Pick a theme in the panel to recolor everything and paint the artboard in that theme's
   background. Pick **Design colors** again before you export.
4. File › Export As › SVG, then `omarchy-icon-tpl to-tpl icon.svg`.

To edit an existing template: `omarchy-icon-tpl to-svg icon.svg.tpl`, open the SVG, select all,
then click **Add Role Swatches** to link its colors to the role swatches.

The panel lists the themes installed when it was built. Run `vectorcraft-panel/build.sh` again
after you add a theme, then open the new `.wasm` in VectorCraft.

## Inkscape

Pick "Omarchy icon roles" from the palette menu at the bottom of the window. Save as Plain SVG,
then run `omarchy-icon-tpl to-tpl icon.svg`. Inkscape has no live theme preview.

## Things Omarchy's icons can't use

The dock and launcher draw icons with QtSvg, which ignores clip paths, masks and filters (blurs,
drop shadows). `to-tpl` warns about these, about text and embedded images, and about any color
that isn't a Design color: such a color stays the same in every theme.
