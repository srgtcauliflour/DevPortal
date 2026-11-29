# iPhone physical-device testing

## Simulator CI

The normal iOS Build workflow uses GitHub's `xcode-27` runner and builds the iOS 27 Simulator target. This checks compilation but does not create an installable IPA.

## Signed Ad Hoc IPA

The manual **iOS Ad Hoc IPA** workflow archives and exports a signed IPA for registered test devices. Before running it, add these four repository Actions secrets under **Settings → Secrets and variables → Actions**:

| Secret | Value |
|---|---|
| `IOS_DISTRIBUTION_P12_BASE64` | Base64-encoded Apple Distribution certificate P12 |
| `IOS_DISTRIBUTION_P12_PASSWORD` | Password for that P12 |
| `IOS_ADHOC_PROFILE_BASE64` | Base64-encoded Ad Hoc provisioning profile for `org.devportal.app` |
| `IOS_TEAM_ID` | Apple Developer Team ID matching the certificate and profile |

On macOS, create the base64 values without line breaks:

```sh
base64 -i AppleDistribution.p12 | tr -d '\n'
base64 -i DevPortal.mobileprovision | tr -d '\n'
```

The profile must explicitly identify `org.devportal.app`, belong to the same Team ID, and include the iPhone UDID being tested. The P12 must contain an Apple Distribution identity matching that profile.

Run **Actions → iOS Ad Hoc IPA → Run workflow**. The workflow creates a temporary CI keychain, imports the P12, validates the profile's app identifier and device list, archives with manual signing, exports the Ad Hoc IPA and uploads it as a seven-day artifact. Temporary keychain and signing files are removed even when the job fails.

Never commit P12 files, provisioning profiles, passwords or private keys to the repository. The normal simulator workflow requires no signing secrets.
