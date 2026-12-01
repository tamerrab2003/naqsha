# Publishing Naqsha on the Mac App Store

The App Store edition is built from this repository with `./build-appstore.sh`. It is the free
edition in Apple's sandbox: no Pro, nothing pointing to purchases outside the store. Pro stays on
the direct download from nixpx.com until it is sold through Apple's in-app purchase.

## Once: the account

1. **D-U-N-S number** for Nixpx LLC (free): look it up or request it through Apple's page,
   <https://developer.apple.com/enroll/duns-lookup/>. Allow up to two weeks.
2. **Enroll** in the Apple Developer Program as an organization, with that number:
   <https://developer.apple.com/programs/enroll/>.
3. **Small Business Program** (15% commission instead of 30% on paid apps and in-app purchases,
   for later): <https://developer.apple.com/app-store/small-business-program/>.

## Once: signing

In <https://developer.apple.com/account/resources>:

1. **Identifiers › +** › App IDs › App: description "Naqsha", Bundle ID **explicit**,
   `com.nixpx.naqsha`. No extra capabilities.
2. **Certificates › +**, twice. Each asks for a signing request: in Keychain Access, menu
   Keychain Access › Certificate Assistant › Request a Certificate From a Certificate Authority,
   your email, "Saved to disk".
   - **Mac App Distribution**: signs the app. It appears in Keychain as
     "3rd Party Mac Developer Application: Nixpx LLC (TEAMID)".
   - **Mac Installer Distribution**: signs the package. It appears as
     "3rd Party Mac Developer Installer: Nixpx LLC (TEAMID)".
   Download both and double-click them to add them to your keychain.
3. **Profiles › +** › Distribution › **Mac App Store Connect**, App ID `com.nixpx.naqsha`, the
   Mac App Distribution certificate. Name it "Naqsha App Store" and download it.

To see the exact certificate names: `security find-identity -v -p codesigning` (the Installer
one shows with `security find-identity -v`).

## Once: the app record

In <https://appstoreconnect.apple.com> › Apps › + › New App:
- Platform **macOS**, name **Naqsha** (it must be unique on the store; if taken, e.g.
  "Naqsha Diagrams"), language English (U.S.), bundle ID `com.nixpx.naqsha`, SKU `naqsha-mac`.
- Then fill in: category (Graphics & Design; secondary Productivity), price (Free), age
  rating, App Privacy ("Data Not Collected"), support URL and privacy-policy URL on nixpx.com,
  description, keywords, screenshots (16:10, e.g. 2880 × 1800).

## Each release

```sh
export APP_IDENTITY="3rd Party Mac Developer Application: Nixpx LLC (TEAMID)"
export PKG_IDENTITY="3rd Party Mac Developer Installer: Nixpx LLC (TEAMID)"
export PROFILE=~/Downloads/Naqsha_App_Store.provisionprofile
./build-appstore.sh
```

1. Open **Transporter** (free, from the Mac App Store), sign in with the developer account,
   drag in `dist/appstore/Naqsha-<version>.pkg`, click **Deliver**. Problems Apple finds in the
   package show here within minutes.
2. In App Store Connect, the build appears under the app after processing (about 15 to 30
   minutes). Try it first through **TestFlight** if you like.
3. On the version page, pick the build, answer the export-compliance question (already answered
   in the app: no non-exempt encryption), and **Submit for Review**. Review usually takes one
   to three days.

The version comes from `Cargo.toml`; each upload gets a new build number automatically.

## What the sandbox changes

- Naqsha can only open files the user picks (open, save, export, drag and drop, Finder) and
  keeps access to recent files and stencil folders with security-scoped bookmarks.
- Settings, templates and recovery files live in the app's container
  (`~/Library/Containers/com.nixpx.naqsha`), so the App Store edition starts with fresh
  settings next to a direct-download install.
- Links in a diagram to other files on disk open only if those files were opened before.
