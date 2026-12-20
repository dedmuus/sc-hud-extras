// SPDX-FileCopyrightText: Cloud Imperium Games
//
// SPDX-License-Identifier: LicenseRef-StarCitizen-Developer-Terms

export const LS_KEY = "telemetry-address";
export const DEFAULT_ADDRESS = "127.0.0.1:2942";

export const LS_PASSPHRASE_KEY = "telemetry-passphrase";
/** The game rejects a longer passphrase. */
export const MAX_PASSPHRASE_LENGTH = 128;
/** The game throttles wrong passphrases per second, so wait this long after a rejection before the next call. */
export const AUTH_RETRY_DELAY_MS = 1000;
