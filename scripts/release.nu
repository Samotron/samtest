#!/usr/bin/env nu

def main [version?: string, release?: int] {
  let base_version = if $version == null { (date now | format date "%Y.%-m.%-d") } else { $version }
  let v = if $version == null and $release != null { $"($base_version)-($release)" } else if $version != null and $release != null and ($base_version | str contains "-") == false { $"($base_version)-($release)" } else { $base_version }
  let tag = if $version == null {
    let base_tag = (date now | format date "%Y.%m.%d")
    if $release != null { $"v($base_tag)-($release)" } else { $"v($base_tag)" }
  } else {
    $"v($v)"
  }

  print $"Releasing version ($v)"

  # update versions
  update_version "crates/samtest-core/Cargo.toml" $v
  update_version "crates/samtest-macros/Cargo.toml" $v
  update_version "crates/samtest/Cargo.toml" $v
  update_version "crates/samtest-cli/Cargo.toml" $v

  update_dep_version "crates/samtest/Cargo.toml" "samtest-core" $v
  update_dep_version "crates/samtest/Cargo.toml" "samtest-macros" $v
  update_dep_version "crates/samtest-cli/Cargo.toml" "samtest-core" $v

  print "Running cargo test"
  ^cargo test

  print $"Creating git tag ($tag)"
  ^git add .
  ^git commit -m $"release: ($v)"
  ^git tag $tag

  print "Push with: git push --tags"
}

def update_version [path: string, version: string] {
  let content = (open --raw $path)
  let updated = ($content | str replace -r 'version = "[^"]+"' $'version = "($version)"')
  $updated | save -f $path
}

def update_dep_version [path: string, name: string, version: string] {
  let content = (open --raw $path)
  let pattern = $'($name) = \{[^\}]*version = "[^"]+"[^\}]*\}'
  let replacement = $'($name) = { path = "../($name)", version = "($version)" }'
  let updated = ($content | str replace -r $pattern $replacement)
  $updated | save -f $path
}
