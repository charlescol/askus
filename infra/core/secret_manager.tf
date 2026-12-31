resource "google_project_service" "secret_manager" {
  project            = var.project_id
  service            = "secretmanager.googleapis.com"
  disable_on_destroy = false
}

locals {
  secrets = toset([
    "OPENAI_API_KEY",
    "MATRIX_ACCESS_TOKEN",
  ])
}

resource "google_secret_manager_secret" "app" {
  for_each = local.secrets

  project   = var.project_id
  secret_id = each.key

  replication {
    auto {}
  }

  depends_on = [
    google_project_service.secret_manager
  ]
}
