group "default" {
  targets = ["rust-av", "node-av", "docker-sovereign"]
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
  context    = "apps/prime-server"
  dockerfile = "Dockerfile.node"
  platforms  = ["linux/amd64", "linux/arm64"]
  attest     = ["type=sbom", "type=provenance"]
  args = {
    BASE_IMAGE = "gcr.io/distroless/nodejs24-debian12:nonroot"
  }
}

# av-sovereign: gateway image bound to the .av sealed artifacts (docker.av).
# Builds from the .av repo root with Dockerfile.av, same binary as rust-av.
target "docker-sovereign" {
  context    = "."
  dockerfile = "Dockerfile.av"
  platforms  = ["linux/amd64", "linux/arm64"]
  attest     = ["type=sbom", "type=provenance"]
  args = {
    BASE_IMAGE = "gcr.io/distroless/cc-debian12:nonroot"
  }
}