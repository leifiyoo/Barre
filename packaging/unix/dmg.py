# The window of the disk image on macOS: Barre on the left, the folder
# Applications on the right, an arrow between them. packaging/unix/build.sh gives
# `app` and `here` to dmgbuild.
format = "UDZO"
files = [defines["app"]]
symlinks = {"Applications": "/Applications"}
# dmg@2x.png beside it serves sharp screens.
background = defines["here"] + "/dmg.png"
default_view = "icon-view"
window_rect = ((200, 120), (640, 400))
icon_size = 128
text_size = 13
icon_locations = {"Barre.app": (170, 190), "Applications": (470, 190)}
