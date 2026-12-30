"""The settings for the disk image. The script build.sh gives this file to the tool dmgbuild."""
import os.path

app = defines["app"]
name = os.path.basename(app)
files = [app]
symlinks = {"Applications": "/Applications"}
icon = os.path.join(app, "Contents/Resources/AppIcon.icns")
# The tool also finds the picture with "@2x" in its name for sharp screens.
background = "packaging/art/macos-background.png"
format = "UDZO"
# The height contains the title bar. The picture is a little higher than the free area, so there is no empty line at the bottom.
# The bars of the Finder can cover the lower 120 points, so that part of the picture has no text.
window_rect = ((300, 300), (660, 448))
# The white sheets of the picture are at the same places as the icons.
icon_locations = {name: (170, 200), "Applications": (490, 200)}
# Some people let the Finder show hidden files. For them, the two files of the disk image itself are far below the visible part.
icon_locations |= {".background.tiff": (170, 1000), ".VolumeIcon.icns": (490, 1000)}
default_view = "icon-view"
icon_size = 112
text_size = 14
