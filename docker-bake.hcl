group "default" {
  targets = ["rust-av", "node-av"]
}

target "rust-av" {
  context    = "."
  dockerfile = "Dockerfile"
  platforms  = ["linux/amd64", "linux/arm64"]
  attest     = ["type=sbom", "type=provenance"]
  args = {
    BASE_IMAGE = "gcr.io/distroless/cc-debian12:nonroot"
  }
}

target "node-av" {
  context    = "01_apps/prime-server"
  dockerfile = "Dockerfile.node"
  platforms  = ["linux/amd64", "linux/arm64"]
  attest     = ["type=sbom", "type=provenance"]
  args = {
    BASE_IMAGE = "gcr.io/distroless/nodejs24-debian12:nonroot"
  }
}
