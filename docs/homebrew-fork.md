# Installing This Fork With Homebrew

This repository can be used as a personal Homebrew tap for the
`feat/floating-windows--init` branch.

## Install Once

```sh
brew tap itsweller/paneru https://github.com/itsWeller/paneru
brew install itsweller/paneru/paneru --HEAD
```

If Paneru is already installed from another tap, reinstall from this tap:

```sh
brew reinstall itsweller/paneru/paneru --HEAD
```

Paneru manages its own launchd service. After installing or reinstalling,
restart that service with:

```sh
paneru restart
```

If this is the first time this binary path has run on the machine, grant it
Accessibility access in:

```text
System Settings -> Privacy & Security -> Accessibility
```

## Brewfile

Add these lines to your Brewfile:

```ruby
tap "itsweller/paneru", "https://github.com/itsWeller/paneru"
brew "itsweller/paneru/paneru", args: ["HEAD"]
```

`args: ["HEAD"]` is intentional: it tells Homebrew to build from the
`feat/floating-windows--init` branch declared in `Formula/paneru.rb`.
The fully qualified formula name keeps this fork selected even if the upstream
`karinushka/paneru` tap is also present.

If you want unqualified `brew install paneru` commands to resolve to this fork,
untap the upstream formula after switching:

```sh
brew untap karinushka/paneru
```

## Refreshing The Branch Build

When this branch changes and you want Homebrew to rebuild from the latest
branch head:

```sh
brew update
brew reinstall itsweller/paneru/paneru --HEAD
paneru restart
```

For a fully immutable install, cut a Git tag for the forked build and update the
formula's `url`, `version`, and `sha256` to point at that tag.
