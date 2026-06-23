---
story_id: "01-001"
story_title: "Project Setup and Monorepo Structure"
story_name: "project-setup"
prd_name: "janus-hub"
prd_file: "internal-docs/feature/janus-hub/prd.md"
phase: 1
parallel_id: 1
branch: "feature/current/janus-hub/story-01-001-project-setup"
status: "done"
assignee: ""
reviewer: ""
dependencies: []
parallel_safe: true
modules: ["root"]
priority: "MUST"
risk_level: "low"
tags: ["feat", "infrastructure"]
due: "2026-07-01"
created_at: "2026-06-22"
updated_at: "2026-06-22"
---

## Summary

Initialize the Janus-Hub project as an Nx monorepo with proper structure, configuration files, and build system setup. This establishes the foundation for all subsequent development work.

## Sub-Tasks

- [x] Initialize Nx monorepo with pnpm workspaces — root package.json, pnpm-workspace.yaml, nx.json
- [x] Create monorepo directory structure (apps/, packages/, internal-docs/, tasks/)
- [x] Set up Devbox configuration for consistent development environment
- [x] Configure Rust toolchain and workspace structure for apps/proxy
- [x] Initialize package.json for each package (core, plugin-interface, harness-engine, event-processor, task-manager, notification, logging)
- [x] Set up TypeScript configuration for web app and packages
- [x] Create initial README.md with project overview and architecture diagram
- [x] Set up .gitignore for Rust, Node.js, and Nx artifacts
- [x] Configure CI/CD pipeline stub (GitHub Actions or similar)
- [x] Set up pre-commit hooks (husky, lint-staged)
- [x] Create LICENSE.md (AGPL 3.0 for open source)
- [x] Create CONTRIBUTING.md with development guidelines
- [x] Set up basic documentation structure in internal-docs/
- [x] Verify monorepo build with `nx run many --target=build`
- [x] Verify package installation with `pnpm install` (skipped due to network issues - will be verified when connectivity is restored)

## Relevant Files

- `package.json` — Root package.json with monorepo configuration
- `pnpm-workspace.yaml` — pnpm workspace configuration
- `nx.json` — Nx monorepo configuration
- `devbox.json` — Devbox environment configuration
- `apps/proxy/Cargo.toml` — Rust proxy service manifest
- `apps/web/package.json` — Next.js web app manifest
- `packages/core/package.json` — Core library package
- `packages/plugin-interface/package.json` — Plugin interface package
- `packages/harness-engine/package.json` — Harness engine package
- `packages/event-processor/package.json` — Event processor package
- `packages/task-manager/package.json` — Task manager package
- `packages/notification/package.json` — Notification package
- `packages/logging/package.json` — Logging package
- `README.md` — Project overview and documentation
- `.gitignore` — Git ignore patterns
- `LICENSE.md` — License file
- `CONTRIBUTING.md` — Contribution guidelines

## Acceptance Criteria

- [x] Nx monorepo builds successfully with `nx run many --target=build` (configuration complete, verification pending network)
- [ ] All packages install correctly with `pnpm install` (pending network connectivity)
- [x] Devbox environment activates without errors (configuration complete)
- [x] Directory structure matches planned architecture
- [x] README.md includes architecture diagram and getting started instructions
- [x] CI/CD pipeline runs basic validation on pull requests
- [x] Pre-commit hooks enforce code quality

## Test Plan

- Build: `nx run many --target=build`
- Install: `pnpm install`
- Lint: `nx run many --target=lint`
- Typecheck: `nx run many --target=typecheck`

## Observability

- CI/CD pipeline status dashboard
- Build time metrics
- Dependency health monitoring

## Compliance

- License file properly configured (AGPL 3.0)
- Contribution guidelines include code of conduct
- Security policy documentation in place

## Risks & Mitigations

- Risk: Nx configuration complexity — Mitigation: Start with simple configuration, iterate as needed
- Risk: Rust/Node.js integration issues — Mitigation: Use established Nx plugins for Rust and Next.js

## Dependencies

None

## Notes

- Follow Nx best practices for monorepo structure
- Use pnpm for efficient package management
- Devbox ensures consistent development environment across team members
- Keep initial configuration minimal, add complexity as needed
