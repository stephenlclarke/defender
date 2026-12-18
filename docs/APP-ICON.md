# App Icon

The icon uses the actual `SpriteId::ENEMY_LANDER` bitmap from the embedded game atlas, with the same white tint used by the live actor renderer. The sprite is centred on black and enlarged with the game's raster renderer. Its shape and colours are not redrawn or generated artwork.

- `assets/icons/defender.png`: 1024-pixel app/repository/README icon.
- `assets/icons/window.png`: 256-pixel icon embedded in the executable for native window icons where Winit supports them (Windows and Linux). macOS ignores this window attribute; the current macOS release is a command-line executable, without an app bundle or Dock icon.

Regenerate both PNG files with `make app-icon`. The source is `examples/generate_app_icon.rs`, which renders the same embedded sprite asset used in the game. The README follows the standard left-floated 200-pixel icon and grouped workflow, release, platform, Sonar and visitor badges.
