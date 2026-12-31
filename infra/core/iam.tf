resource "google_project_iam_member" "terraform_roles" {
  for_each = toset([
    "roles/container.admin",
    "roles/iam.serviceAccountUser",
    "roles/storage.admin",
    "roles/serviceusage.serviceUsageAdmin",
    "roles/servicemanagement.admin",
    "roles/run.admin",
  ])
  project = var.project_id
  role    = each.key
  member  = "serviceAccount:${google_service_account.terraform.email}"
}
resource "google_project_iam_member" "container_deployer_roles" {
  for_each = toset([
    "roles/run.developer",
    "roles/iam.serviceAccountUser",
  ])

  project = var.project_id
  role    = each.key
  member  = "serviceAccount:${google_service_account.container_deployer.email}"
}

resource "google_secret_manager_secret_iam_member" "app" {
  for_each = google_secret_manager_secret.app

  project   = var.project_id
  secret_id = each.value.secret_id

  role   = "roles/secretmanager.secretAccessor"
  member = "serviceAccount:${data.google_service_account.cloud_run_runtime.email}"
}
