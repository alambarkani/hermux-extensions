# Discord Presence for HermuxCode

Shows in your Discord profile that you are using HermuxCode, for how long, and the names of the open file and folder. Everybody who can see your profile can see these names. Paths and contents are never sent.

Needs HermuxCode 0.4.0 or newer on Windows, and the Discord application on the same computer. The browser version of Discord does not work. In Discord, **Settings > Activity Privacy** has to allow sharing your activity.

## Settings

They are in `extension.ron`, which **Open Manifest** in the Extensions view opens. Run **Extensions: Reload Extensions** after a change. An update replaces the file, so note your changes.

| Setting | Meaning |
| --- | --- |
| `application_id` | The Discord application the presence belongs to, see below |
| `name` | The name shown, for example `"Code"` |
| `logo` | `"hermuxcode"`, or `"file_type"` for the icon of the open file. Without an open file, it is always the logo of HermuxCode |
| `show_file` | With `false`, only the language is shown, for example "Editing Rust" |
| `show_folder` | With `false`, the name of the folder is hidden |

## The Discord application

A presence belongs to an application that is registered with Discord. The extension comes with the id of the one named "HermuxCode", so there is nothing to set up.

To use your own, create an application in the [Discord Developer Portal](https://discord.com/developers/applications) and copy its **Application ID** into `application_id`. The id is public, not a secret. Never put the client secret or a bot token into the manifest.
