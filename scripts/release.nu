#!/usr/bin/env nu

def main [version?: string] {
  let v = if $version == null { (date now | format date "%Y.%-m.%-d") } else { $version }
  let tag = if $version == null { $"v((date now | format date "%Y.%m.%d"))" } else { $"v($version)" }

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
