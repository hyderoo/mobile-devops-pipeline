terraform {
  required_version = ">= 1.5"
  required_providers {
    render = {
      source  = "render-oss/render"
      version = "~> 1.0"
    }
  }
}

variable "render_api_key" {
  type      = string
  sensitive = true
}

variable "render_owner_id" {
  type = string
}

variable "image_url" {
  type    = string
  default = "ghcr.io/hyderoo/mobile-devops-pipeline/ledger-api:latest"
}

provider "render" {
  api_key  = var.render_api_key
  owner_id = var.render_owner_id
}

resource "render_web_service" "ledger_api" {
  name   = "ledger-api"
  plan   = "free"
  region = "singapore"

  runtime_source = {
    image = {
      image_url = var.image_url
      tag       = "latest"
    }
  }

  health_check_path = "/health"
  env_vars = {
    RUST_LOG = { value = "info" }
  }
}

output "service_url" {
  value = render_web_service.ledger_api.url
}
