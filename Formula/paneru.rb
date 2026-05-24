# frozen_string_literal: true

# Homebrew formula for the Paneru macOS window manager.
class Paneru < Formula
  desc "Sliding, tiling window manager for macOS"
  homepage "https://github.com/itsWeller/paneru"
  url "https://github.com/karinushka/paneru/archive/refs/tags/v0.4.2.tar.gz"
  sha256 "545c05d2b98c1658dd65b4af9d13e2de06ffb400654f18095d4fa49a79e93ca0"
  license "MIT"
  head "https://github.com/itsWeller/paneru.git", branch: "feat/floating-windows--init"

  depends_on "rust" => :build
  depends_on :macos

  def install
    system "cargo", "install", *std_cargo_args
  end

  test do
    assert_match(/^paneru \d+\.\d+\.\d+/, shell_output("#{bin}/paneru --version"))
  end
end
