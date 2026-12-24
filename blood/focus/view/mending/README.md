# `focus.view.mending`

What `focus.view.links` and `focus.view.broken` do with a broken link, said the same way in both: `ways` lists what can be done, `buttons` draws the likeliest at the end of a row, `label_of` names them in a menu and `act_of` is what the vault is asked for.

The window calls `told(m, act, outcome)` when a `LinkWords` or a `PointLinks` is done, shows the `Notice` that it gives, if any, and says `vault_changed` to both panels. The undo of the notice is an act.
