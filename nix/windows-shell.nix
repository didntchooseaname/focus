{
  mkShellNoCC,
  llvmPackages_22,
  librsvg,
  python3,
  xwin,
}:

mkShellNoCC {
  packages = [
    llvmPackages_22.lld
    llvmPackages_22.llvm
    librsvg
    python3
    xwin
  ];
  WINDOWS_CLANG = "${llvmPackages_22.clang-unwrapped}/bin/clang";
  shellHook = ''export PATH="$HOME/.blood/bin:$PATH"'';
}
