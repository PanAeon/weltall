{ pkgs ? import <nixpkgs> { } }:

let
  dlopenLibraries = with pkgs; [
    libxkbcommon

    # GPU backend
    vulkan-loader
    # libGL

    # Window system
    wayland
    # libxcb
    # libxkbcommon
    # xorg.libX11
    # xorg.libXcursor
    # xorg.libXi
  ];
in pkgs.mkShell {
  buildInputs = with pkgs; [
    alsa-lib
    udev
    pipewire
    fontconfig
    libxcb
    libxkbcommon

    glib
    atk
    gdk-pixbuf
    alsa-lib
    cairo
    gtk3
    
  ];
  nativeBuildInputs = with pkgs; [
    pkg-config
    rustPlatform.bindgenHook
    # wgsl-analyzer
    # cargo
    # rustc
  ];

  env.RUSTFLAGS = "-C link-arg=-Wl,-rpath,${pkgs.lib.makeLibraryPath dlopenLibraries}";
}
