# Super-admin workflow governance checklists

This repository includes a governance workflow for infrastructure changes that impact CI/CD execution policy.

## What is enforced

The workflow `.github/workflows/super-admin-workflow-governance.yml` validates:

1. Workflow files define explicit `permissions`.
2. Third-party actions are pinned to full commit SHAs.
3. Pull requests changing governed workflow or admin checkout surfaces include a completed super-admin checklist.
4. Super-admin authorization coverage is explicitly acknowledged in the PR checklist.
5. UI/Android invoice accessibility metadata contract updates are acknowledged (or marked N/A).

## Trigger model

- **Pull request**: Runs when workflow files or workflow validation scripts change.
- **Scheduled**: Runs every weekday at `04:15 UTC` for continuous governance checks.
- **Manual**: Can be started with `workflow_dispatch`.

## Required PR checklist items

For governed changes, the PR body must include the checklist defined in:

- `.github/PULL_REQUEST_TEMPLATE/super-admin-workflow.md`

The validation gate requires all checklist items to be checked (`[x]`).
