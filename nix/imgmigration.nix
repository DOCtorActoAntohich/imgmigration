{
  lib,
  makeRustPlatform,

  rust-toolchain,
}:
let
  rust-platform = makeRustPlatform {
    cargo = rust-toolchain;
    rustc = rust-toolchain;
  };
in
rust-platform.buildRustPackage {
  name = "imgmigration";
  src = ../.;
  cargoLock = {
    lockFile = ../Cargo.lock;
    allowBuiltinFetchGit = true;
  };

  meta = {
    platforms = lib.systems.doubles.darwin ++ lib.systems.doubles.linux;
  };
}
