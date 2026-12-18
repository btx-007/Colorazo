# Code signing (Windows)

Colorazo's Windows installer is to be signed the same way as Silverazo's, through **SignPath Foundation's free
signing for open-source projects**. The signed files name "SignPath Foundation" as publisher; the product name stays
"Colorazo". The public policy text is in the README ("Privacy" and "Code signing policy" sections), as
SignPath's terms (https://signpath.org/terms) require.

## What is already in the repository

- `colorazo.exe`, `colorazo-launch.exe` and `colorazo-cli.exe` carry product name "Colorazo", a
  description and the workspace version (`build.rs` in each program crate, `winresource`). SignPath checks
  these.
- `.github/workflows/package.yml` has a signing step in the `windows` job. It runs **only for version tags**
  and **only when** the repository variable `SIGNPATH_ORGANIZATION_ID` is set. Otherwise the MSI is
  published unsigned, as before. The job uploads the unsigned MSI, sends it to SignPath, waits up to an hour
  for the maintainer's approval on signpath.io, then publishes the signed MSI.

## Steps for the maintainer (only you can do these)

1. **Two-factor sign-in on GitHub** (Settings › Password and authentication). SignPath requires it for
   every team member, and also on the SignPath account.
2. **Apply** at https://signpath.org/apply with the repository https://github.com/btx-007/Colorazo,
   the Releases page as the download page, and the README's "Code signing policy" section.
3. When accepted, in the **SignPath web console**:
   - Create the project with slug `colorazo` and link the **GitHub** trusted build system to it.
   - Create a signing policy with slug `release-signing` (release certificate), with yourself as approver.
   - Set the project's artifact configuration (draft below; SignPath's support can check it).
   - Create an API token for a user with *submitter* rights on the project.
4. In **GitHub › Colorazo › Settings › Secrets and variables › Actions**:
   - Variable `SIGNPATH_ORGANIZATION_ID`: the organization ID from the SignPath console.
   - Secret `SIGNPATH_API_TOKEN`: the API token.
5. The next version tag then waits for your approval on signpath.io before the release appears.

## Artifact configuration (draft)

GitHub's upload step wraps the MSI in a zip, so the configuration starts with `<zip-file>`. SignPath signs the
programs inside the MSI first, repackages it, and then signs the MSI.

```xml
<?xml version="1.0" encoding="utf-8"?>
<artifact-configuration xmlns="http://signpath.io/artifact-configuration/v1">
  <zip-file>
    <msi-file path="Colorazo-*-x64.msi">
      <pe-file path="colorazo.exe"><authenticode-sign /></pe-file>
      <pe-file path="colorazo-launch.exe"><authenticode-sign /></pe-file>
      <pe-file path="colorazo-cli.exe"><authenticode-sign /></pe-file>
      <authenticode-sign />
    </msi-file>
  </zip-file>
</artifact-configuration>
```

SignPath's terms also ask that the configuration enforces the product name and version of signed programs
(metadata restrictions, e.g. `product-name="Colorazo"`); add them in the form the SignPath console accepts.

## Not covered

- macOS (needs Apple's paid developer program) and Linux packages stay unsigned.
- Signing does not remove Windows SmartScreen's "protected your PC" warning at once; that goes away as the
  signed downloads build up reputation.
