{ pkgs ? import <nixpkgs> {} }:

let
  guiLibs = with pkgs; [
    wayland
    libxkbcommon
    libGL
    vulkan-loader
    libX11
    libXcursor
    libXi
    libXrandr
  ];
in
pkgs.mkShell {
  nativeBuildInputs = with pkgs; [ pkg-config ];
  buildInputs = guiLibs;
  LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath guiLibs;
}
