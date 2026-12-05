# Sharing levels

_Back to the [README](../README.md)_

## Export patch

`Export patch` in the toolbar makes a `.bps` patch. Players apply it to their own ROM

- The patch holds only what your edit changes
- It checks the original ROM, the patched ROM and the patch itself
- It starts the game normally. `Patched ROM boots straight into this level` is a separate option
- An edit with models from other levels needs the Expansion Pak. The game mod loads those models from the player's own ROM
- `Copy the models into the ROM instead` puts the models in the patch. It gets big (one 4.9 KB model made a 165 KB patch) and holds game data. The export dialog warns you
- With the models copied, the level needs no Expansion Pak, as long as nothing else in it needs the game mod _(see [When the editor adds it](Game-mod.md#when-the-editor-adds-it))_
- Your own imported models are always in the patch

Note: only share levels that use models you have the right to share

## Export level pack

`Export level pack` in the `Export patch` dialog saves the level as a level pack for _[g64coopdx](https://github.com/Eddie-Lack/g64coopdx)_, the online co-op game on PC

- A pack is a folder. Give it a name (1 to 32 plain ASCII characters), then pick where the folder goes. The save dialog's file name is the folder's name
- Your imported models go in the pack's `models.bin`
- In a pack, an imported model can be a platform, just like in a ROM
- Models from other levels don't: the pack names their banks, and each player's game loads them from their own ROM
- A bank is a group of models or textures that the game loads together
- The pack also names the texture banks of those models' sprites (flat pictures, like garibs). g64coopdx needs them
- The status bar tells you when your pack uses models from other levels
- The pack holds no game data
- Enemies and powerups from other levels count as models from other levels too
- A platform turned around (about Y, like a door swinging) is fine: the pack keeps the turn, the same way g64coopdx's Forge saves it

It refuses:

- a level with rotations or scales that only the Expansion Pak game mod applies. `Export level pack` is grayed out for it. That's any rotation or scale on enemies, powerups or water, a platform's `SetActorScale`, a platform tilted forward or sideways, and a turned platform that spins, rocks or follows another platform
- a model made with `New look` (other textures on one of the game's models)
- an imported model as a cameo (a background the game animates). Use it as `Scenery`, `Background` or `Platform`
- an imported model with the name of the ball or the hand (`gball`, `cball`, `GShinL`, `GShinR`, `gbl_bt`). That name comes from the file's name when you imported it. `Remove` the model in the Models tab, give its file another name, import it again and place the new model
- more than 4 MB of imported models, or models from more than 4 banks of each kind (object banks and texture banks). The texture banks of the sprites count too

### Playing a pack

- The host starts g64coopdx with `--pack FOLDER`, the pack's folder
- Players who join without the pack get asked if they want to download it from the host
- The level shows up when you enter the level it takes the place of

_See g64coopdx's [playing online](https://github.com/Eddie-Lack/g64coopdx/blob/main/docs/playing-online.md#a-custom-level) page_

## The patcher

The patcher is a page for players, `patcher.html` (`web/patcher.html` in the source). It's one file and it works offline

`More` > `Patcher ↗` in the toolbar saves it in the user folder and opens it. Share it with your patch

1. Open it in a browser
2. Choose your Glover (USA) ROM (`.z64`, `.v64` or `.n64`)
3. Choose the `.bps` patch
4. Click `Create patched ROM`

- Your ROM never leaves the page
- It refuses a wrong ROM or a damaged patch
- Any other BPS patcher works too, on a `.z64` ROM

## Level files

- These are in the toolbar's `More` menu
- `Export XML` saves the level as an XML file, in _[libgarib](https://github.com/naclomi/libgarib)_'s format
- `Import XML` reads one back. It checks the file first and tells you what's wrong, by element
- `.lev` saves the level the way the game stores it
- The file size limit is 4 MB

Note: an XML or `.lev` that uses your own models or models from other levels, or rotates or scales enemies, platforms, powerups or water, only works in a ROM the editor built. The editor warns you
