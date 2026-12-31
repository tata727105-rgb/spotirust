# Spotirust 1.0.2

## What’s new

- **One bundled app icon:** Spotirust now always uses its bundled green icon. The App icon picker and alternate icon choices have been removed.
- **Automatic cleanup of old generated icons:** On Windows and Linux, leftover alternate icons that Spotirust created are removed or reset to the bundled icon. Custom icons chosen by hand for shortcuts or desktop entries are left alone.
- **Existing settings keep working:** Settings files that still contain an old icon choice load normally, with no reset of other preferences.
- **Welcome screen:** The welcome header now shows the bundled Spotirust icon.
- **Update checks:** Update checks now run only when opened from Settings.
- **macOS icon artwork:** Updated the macOS icon source artwork to match the bundled Spotirust icon.
- **Linux packaging:** Linux packages now use the bundled icon asset following the removal of the old logo files.
