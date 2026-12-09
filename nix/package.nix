{ rustPlatform, ... }:
rustPlatform.buildRustPackage {
  pname = "woosh";
  version = "0.1.0";

  src = ../.;

  cargoLock.lockFile = ../Cargo.lock;

  buildFeatures = [ "cli" ];

  meta = {
    description = "a rust qmd executor";
    mainProgram = "woosh";
  };
}
