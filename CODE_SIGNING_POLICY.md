
# DAMN Code Signing Policy

## 1. Purpose

This document defines the code signing policy for official DAMN releases.

The purpose is to protect users against unauthorized or modified DAMN binaries.

## 2. Official Distribution

Official DAMN binaries are distributed through:

- Official DAMN GitHub repository.
- Official GitHub Releases.
- Other distribution channels approved by project maintainers.

## 3. Build Integrity

Official binaries must be built from source code hosted in the official DAMN repository.

Builds should use automated GitHub Actions workflows.

## 4. Signing Authorization

Code signing must only be performed for authorized DAMN releases.

Signing credentials must never be committed to the source repository.

## 5. Verification

Users should be able to verify official releases through published checksums and available digital signatures.

## 6. Security

- Signing credentials must be protected.
- Unauthorized signing requests must be rejected.
- Release artifacts must be checked before distribution.
- Security issues should be reported privately to project maintainers.

## 7. Policy Updates

This policy may be updated as DAMN's release and security processes evolve.
