#!/bin/sh
# Builds Android's ICU (the android.icu package) from AOSP external/icu: the classes into
# target/framework/icu-classes, which framework/build.sh compiles the framework against and
# puts in framework.jar, and ICU's data (Android's
# time zones among it) and license into target/framework/icu/, which ship
# beside it. The sources are fetched once into target/aosp and used as they are, but for
# framework/icu/src (where the data is) and data-loading.patch (loading it survives an
# interrupted thread). compile-only/ holds stand-ins of the annotations
# they carry.
set -eu
cd "$(dirname "$0")/../.."
tag=android-15.0.0_r36
commit=0e209d3975ff4a8c132096b14b0e9364a753506e
src=target/aosp/icu-$tag
out=target/framework
stamp=$out/icu-classes/.built
want=$(cat framework/icu/build.sh framework/icu/data-loading.patch $(find framework/icu/src framework/icu/compile-only -name '*.java' | sort) | sha256sum)
[ "$(cat "$stamp" 2>/dev/null)" != "$want" ] || [ ! -f "$out/icu/icudt75l.dat" ] || exit 0

if [ "$(git -C "$src" rev-parse HEAD 2>/dev/null)" != "$commit" ]; then
    rm -rf "$src"
    mkdir -p target/aosp
    git -c advice.detachedHead=false clone -q --depth 1 --filter=blob:none --sparse --branch "$tag" \
        https://android.googlesource.com/platform/external/icu "$src"
    git -C "$src" sparse-checkout set android_icu4j/src/main/java android_icu4j/resources \
        icu4c/source/stubdata
    [ "$(git -C "$src" rev-parse HEAD)" = "$commit" ] ||
        { echo "external/icu $tag is not commit $commit" >&2; rm -rf "$src"; exit 1; }
fi

# The one change to the sources themselves, on a clean checkout each time.
git -C "$src" checkout -q -- .
git -C "$src" apply "$PWD/framework/icu/data-loading.patch"

rm -rf "$out/icu-classes" "$out/icu-stubs" "$out/icu"
mkdir -p "$out/icu-classes" "$out/icu-stubs" "$out/icu"
javac --release 21 -encoding UTF-8 -d "$out/icu-stubs" $(find framework/icu/compile-only -name '*.java')
{
    find framework/icu/src -name '*.java'
    ( cd "$src/android_icu4j/src/main/java" && find . -name '*.java' ) | sed 's|^\./||' |
        while read -r f; do
            [ -f "framework/icu/src/$f" ] || echo "$src/android_icu4j/src/main/java/$f"
        done
} > "$out/icu.sources.txt"
javac --release 21 -XDstringConcat=inline -encoding UTF-8 -nowarn -XDignore.symbol.file \
    -Xlint:none -implicit:none -cp "$out/icu-stubs" -d "$out/icu-classes" "@$out/icu.sources.txt"
cp -R "$src/android_icu4j/resources/." "$out/icu-classes/"
cp "$src/icu4c/source/stubdata/icudt75l.dat" "$out/icu/"
cp "$src/LICENSE" "$out/icu/LICENSE"
# The time zones, which Android keeps apart from the rest (its time zone module).
zones=target/aosp/platform/system/timezone/icu_overlay
mkdir -p "$zones"
for f in metaZones timezoneTypes windowsZones zoneinfo64; do
    [ -s "$zones/$f.res" ] || {
        curl -sSfL --retry 5 -o "$zones/$f.b64" \
            "https://android.googlesource.com/platform/system/timezone/+/refs/tags/$tag/output_data/icu_overlay/$f.res?format=TEXT"
        base64 -d "$zones/$f.b64" > "$zones/$f.tmp"
        rm "$zones/$f.b64"
        mv "$zones/$f.tmp" "$zones/$f.res"
    }
    cp "$zones/$f.res" "$out/icu/"
done
rm -rf "$out/icu-stubs"
echo "$want" > "$stamp"
