{ pkgs ? import <nixpkgs> { } }:
let
  runtimeLibraries = import ./nix/runtime-libraries.nix pkgs;
  buildTools = with pkgs; [ cargo rustc pkg-config ];
  cacheInputs = [ pkgs.stdenv.cc ] ++ buildTools ++ runtimeLibraries;
  cacheKey = builtins.substring 0 16 (builtins.hashString "sha256" (
    builtins.concatStringsSep "\n" (map toString cacheInputs)
  ));
in
pkgs.mkShell {
  packages = buildTools ++ (with pkgs; [ rustfmt ffmpeg ]);
  buildInputs = runtimeLibraries;

  shellHook = ''
    # Cached executables embed Nix store paths, including the ELF interpreter.
    # Use a fresh cache when the compiler, linker or native dependencies change.
    if [ -z "''${CARGO_TARGET_DIR:-}" ] && [ -z "''${CARGO_BUILD_TARGET_DIR:-}" ]; then
      if timelapse_manifest=$(cargo locate-project --workspace --message-format plain 2>/dev/null); then
        export CARGO_TARGET_DIR="''${timelapse_manifest%/*}/target/nix/${cacheKey}"
      fi
      unset timelapse_manifest
    fi

    # winit loads these libraries at runtime, outside the linker's search path.
    export LD_LIBRARY_PATH="${pkgs.lib.makeLibraryPath runtimeLibraries}''${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
    if [ -d /run/opengl-driver/lib ]; then
      export LD_LIBRARY_PATH="/run/opengl-driver/lib:$LD_LIBRARY_PATH"
    fi

    # Remote development sessions can inherit a Wayland display that is absent.
    # Preserve native Wayland and inherited socket FDs whenever available.
    if [ -n "''${DISPLAY:-}" ] && [ -n "''${WAYLAND_DISPLAY:-}" ] && [ -z "''${WAYLAND_SOCKET:-}" ]; then
      case "$WAYLAND_DISPLAY" in
        /*) timelapse_wayland_socket="$WAYLAND_DISPLAY" ;;
        *) timelapse_wayland_socket="''${XDG_RUNTIME_DIR:-}/$WAYLAND_DISPLAY" ;;
      esac
      if [ ! -S "$timelapse_wayland_socket" ]; then
        unset WAYLAND_DISPLAY
        echo "Wayland socket unavailable; using X11 ($DISPLAY)."
      fi
      unset timelapse_wayland_socket
    fi
  '';
}
