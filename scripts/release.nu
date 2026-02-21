#!/usr/bin/env nu

def main [version?: string, suffix?: string] {
  let base_version = if $version == null { (date now | format date "%Y.%-m.%-d") } else { $version }
  let base_tag = (date now | format date "%Y.%m.%d")
  let resolved_suffix = if $suffix != null {
    $suffix
  } else if $version == null {
    let tags = (^git tag --list $"v($base_tag)*" | lines)
    if ($tags | is-empty) { null } else {
      let suffixes = ($tags
        | each { |t|
            let rest = ($t | str replace $"v($base_tag)" "")
            if $rest == "" { null } else if ($rest | str starts-with "-") { $rest | str substring 1.. } else { null }
          }
        | where { |s| $s != null }
      )
      let alphabet = "abcdefghijklmnopqrstuvwxyz"
      let letter_suffixes = ($suffixes
        | each { |s| $s | str downcase }
        | where { |s| ($s | str length) == 1 and ($alphabet | str contains $s) }
      )
      if ($letter_suffixes | is-empty) {
        "a"
      } else {
        let indexes = ($letter_suffixes | each { |s| $alphabet | str index-of $s })
        let max_index = ($indexes | math max)
        if $max_index == 25 {
          error make { msg: $"Daily tag suffix exhausted for ($base_tag). Use --suffix." }
        } else {
          let start = $max_index + 1
          let end = $start + 1
          $alphabet | str substring $start..$end
        }
      }
    }
  } else {
    null
  }
  let v = if $resolved_suffix != null and ($base_version | str contains "-") == false {
    $"($base_version)-($resolved_suffix)"
  } else {
    $base_version
  }
  let tag = if $version == null {
    if $resolved_suffix != null { $"v($base_tag)-($resolved_suffix)" } else { $"v($base_tag)" }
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
