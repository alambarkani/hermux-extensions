# Discord Presence for HermuxCode

Shows in your Discord profile that you are using HermuxCode, for how long, and the names of the open file and folder. Everybody who can see your profile can see these names. Paths and contents are never sent.

Needs HermuxCode 0.5.0 or newer on Windows, and the Discord application on the same computer. The browser version of Discord does not work. In Discord, **Settings > Activity Privacy** has to allow sharing your activity.

## Settings

Open **Discord Presence** in the Extensions view and choose **Settings**. Changes apply immediately and stay after an update. There you can pick the shown name and logo, and hide the names of the file and the folder.

## The Discord application

A presence belongs to an application that is registered with Discord. The extension comes with the id of the one named "HermuxCode", so there is nothing to set up.

To use your own, create an application in the [Discord Developer Portal](https://discord.com/developers/applications) and copy its **Application ID** into `application_id` in `extension.ron`. An update replaces that file, so keep the id. The id is public, not a secret. Never put the client secret or a bot token into the manifest.

## Licenses

The extension is available under the MIT license. The libraries in its program have licenses of their own. Both are in the `licenses` folder.
