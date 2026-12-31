resource "google_project_service" "cloud_run" {
  project            = var.project_id
  service            = "run.googleapis.com"
  disable_on_destroy = false
}

data "google_secret_manager_secret" "app" {
  for_each = toset([
    "OPENAI_API_KEY",
    "MATRIX_ACCESS_TOKEN",
  ])

  project   = var.project_id
  secret_id = each.key
}

resource "google_cloud_run_v2_service" "app" {
  project  = var.project_id
  name     = var.cloud_run_name
  location = var.region

  deletion_protection = false
  ingress             = "INGRESS_TRAFFIC_INTERNAL_ONLY"

  template {
    service_account = data.google_service_account.cloud_run_runtime.email

    scaling {
      max_instance_count = 1
    }

    containers {
      image   = var.cloud_run_initial_image
      command = ["/usr/local/bin/askus-api"]

      dynamic "env" {
        for_each = google_secret_manager_secret.app

        content {
          name = env.key

          value_source {
            secret_key_ref {
              secret  = env.value.secret_id
              version = "1"
            }
          }
        }
      }

      env {
        name  = "MATRIX_ROOM_ID"
        value = var.matrix_room_id
      }
      env {
        name  = "RUST_LOG"
        value = "info"
      }

      env {
        name  = "OPENAI_API_URL"
        value = "https://api.openai.com/v1/responses"
      }
    }
  }

  lifecycle {
    ignore_changes = [
      template[0].containers[0].image,
    ]
  }

  depends_on = [
    google_project_service.cloud_run,
    google_secret_manager_secret_iam_member.app
  ]
}
