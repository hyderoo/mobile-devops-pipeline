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

variable "repo_url" {
  type    = string
  default = "https://github.com/hyderoo/mobile-devops-pipeline"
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
    docker = {
      repo_url        = var.repo_url
      branch          = "main"
      dockerfile_path = "./Dockerfile"
      context         = "backend"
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
