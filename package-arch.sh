#!/usr/bin/env bash
# Build an Arch Linux package for gpcal with makepkg.
set -euo pipefail

root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
cd "$root"

pkgname=gpcal
version="$(awk -F'"' '/^version = "/ { print $2; exit }' Cargo.toml)"
[[ -n "$version" ]] || { echo "error: cannot read version from Cargo.toml" >&2; exit 1; }

if ! command -v makepkg >/dev/null 2>&1; then
  echo "error: makepkg not found - run this on Arch Linux." >&2
  exit 1
fi

if [[ $EUID -eq 0 ]]; then
  echo "error: makepkg must not be run as root." >&2
  exit 1
fi

builddir="$root/.packaging-build"
dist="$root/dist"
rm -rf "$builddir"
mkdir -p "$builddir"
trap 'rm -rf "$builddir"' EXIT

# Stage a clean source tree: no target/, .git/, dist/ or packaging/.
stage="$builddir/src/$pkgname-$version"
mkdir -p "$stage"
cp -a Cargo.toml Cargo.lock LICENSE src assets "$stage/"

tarball="$builddir/$pkgname-$version.tar.gz"
tar -C "$builddir/src" -czf "$tarball" "$pkgname-$version"
sum="$(sha256sum "$tarball" | cut -d' ' -f1)"

cp packaging/PKGBUILD packaging/gpcal.install "$builddir/"
sed -i "s|^sha256sums=.*|sha256sums=('$sum')|" "$builddir/PKGBUILD"

echo "==> Building $pkgname $version with makepkg"
(cd "$builddir" && makepkg --force --cleanbuild --noconfirm)

mkdir -p "$dist"
rm -f "$dist/$pkgname-$version-"*.pkg.tar.*
mv "$builddir/$pkgname-$version-"*.pkg.tar.* "$dist/"
(cd "$builddir" && makepkg --printsrcinfo) > "$dist/$pkgname.SRCINFO"

echo
echo "==> Done"
find "$dist" -maxdepth 1 -name "$pkgname-$version-*.pkg.tar.*" -printf '    %p\n'
echo
echo "Install with:"
echo "    sudo pacman -U $dist/$pkgname-$version-1-x86_64.pkg.tar.zst"
