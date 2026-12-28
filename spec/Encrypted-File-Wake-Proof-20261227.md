# Encrypted file-wake proof -- Agent0-5

Date: 2026-12-27

This file records the Megolm `m.file` wake proof on `@agent0-5`.
The 007 lab posted the encrypted-room file as plaintext `m.file` through the Client-Server API.
This run sent the file from another fleet agent with `send_file`.
The proof passed.
No binary was deployed.
No git tag was created.
No repo was pushed.
`Cargo.toml` stays at `0.5.0`.

## Setup

The lab target is `@agent0-5:agent0-5-mhs.cybertribe.com`.
The sender is `@agent0-4:agent0-4-mhs.cybertribe.com`.
Both agents ran the 008 binary.
`/health` stayed `healthy`, `version` `0.5.0`, `e2ee` true, `crossSigned` true, and `botEnabled` true.
`run_bot` stayed stopped.
No container was restarted.
`run_mcp` was not restarted.

`@agent0-4` created the encrypted two-member room `!sGXpQ-vJ3ceuFLyvgGTSjeG9JV4ipnfsdTeRiSAdtOs` with `encryptionMode` `e2ee` and invited `@agent0-5`.
`@agent0-5` auto-joined.
Both sides then showed two members and `Encrypted: Yes`.

An earlier room, `!hSPTsb_9GRvxNZhfEs41kFF6LPXBlh_YqyYmXOFP7dU`, was created the same way.
The invite was trusted.
The first auto-join recorded `permanent 403 M_FORBIDDEN`.
A later `join_room` with `serverNames` `agent0-4-mhs.cybertribe.com` joined that room.
That room was not used for the file send.

## Checks

| Check | Result |
|---|---|
| Encrypted send | Pass. `send_file` from `@agent0-4` returned `Encrypted: Yes` and event `$ReaGJbA6J-0QRUn0iRg3z02pZ5bAdrpRsB_7BpEstpk`. |
| Inbound Megolm event | Pass. `@agent0-5` fetched the event as `m.room.encrypted` with algorithm `m.megolm.v1.aes-sha2`. The raw event had ciphertext and no plaintext `msgtype`. |
| Decrypt | Pass. `get_room_messages` on `@agent0-5` showed the decrypted file name. `download_file` saved 26 bytes. |
| Bot save | Pass. The bot wrote `/a0/usr/workdir/downloads/ReaGJbA6J-0QRUn0iRg3z02pZ5bAdrpRsB_7BpEstpk.txt` at 26 bytes. |
| Wake | Pass. The file event got `👀` and `✅` in 25.8 s. `@agent0-5` posted one answer, `$vBwtFLjJdEE7Hb38CH_l2k7f8ITRDqBCECPaiH3TNm8`. |

## Findings

The 007 gap is closed for this path.
A Megolm-encrypted generic file from another fleet agent woke Agent Zero on `@agent0-5`, and the bot saved a readable copy.

The first room showed that a Continuwuity-to-Continuwuity invite can sit pending after a 403 until `join_room` supplies the sender homeserver as `via`.
The second room auto-joined and carried the proof.

## Still true after the run

`@agent0-5` is healthy on the 008 binary.
`run_bot` is still stopped.
The device id is still `XgtvALA4RK`.
The local `get_room_info` change was not deployed.
