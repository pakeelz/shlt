{
  pkgs,
  lib,
  rustPlatform,
  pkg-config,
  aws-lc,
  makeWrapper,
  openssl,
  libnotify,
  version,
  src,
}:

rustPlatform.buildRustPackage {
  pname = "shlt";
  inherit version src;

  cargoLock = {
    lockFile = ../Cargo.lock;
  };

  nativeBuildInputs = [
    pkg-config
    makeWrapper
  ];

  buildInputs = [
    openssl
    aws-lc
    libnotify
  ];

  postInstall = ''
    wrapProgram $out/bin/shlt \
      --prefix PATH : ${lib.makeBinPath [ pkgs.libnotify ]}
  '';
}
