# Builds the application and SSR images from the repository root:
#   docker buildx bake -f docker/docker-bake.hcl --set '*.platform=linux/arm64'
#   REGISTRY=ghcr.io/wentthefox TAGS=abc1234,latest docker buildx bake -f docker/docker-bake.hcl --push
variable "REGISTRY" { default = "localhost:5000" }
variable "TAGS" { default = "dev" }
variable "GIT_COMMIT_HASH" { default = "unknown" }
variable "GIT_COMMIT_DATE" { default = "unknown" }

group "default" { targets = ["app", "ssr"] }

target "app" {
  context    = "."
  dockerfile = "docker/Dockerfile"
  target     = "app"
  platforms  = ["linux/amd64", "linux/arm64"]
  args = {
    GIT_COMMIT_HASH = GIT_COMMIT_HASH
    GIT_COMMIT_DATE = GIT_COMMIT_DATE
  }
  tags = [for t in split(",", TAGS) : "${REGISTRY}/sledgehammertime-app:${t}"]
}

target "ssr" {
  context    = "."
  dockerfile = "docker/Dockerfile"
  target     = "ssr"
  platforms  = ["linux/amd64", "linux/arm64"]
  args = {
    GIT_COMMIT_HASH = GIT_COMMIT_HASH
    GIT_COMMIT_DATE = GIT_COMMIT_DATE
  }
  tags = [for t in split(",", TAGS) : "${REGISTRY}/sledgehammertime-ssr-rusted:${t}"]
}
