# focus.semantic

What the search by meaning is made of, without a server and without a task: `focus.meaning` has those.

```blood
for passage in focus.semantic.passages_of(text) { passage.words(title, text) }   // what a model reads
let ix = focus.semantic.Index.open(root, model, file)? ?? focus.semantic.Index.new(model)?
ix.put(focus.semantic.Reading { path, stamp, text_hash, parts })
ix.find(vector, 20)                                                             // the closest notes, each once
ix.save(root, file)?
ix.close()?
```

- A passage is a part of a section, from 600 to 1,000 characters where the text allows it. Properties are
  left out, and a block of code stays whole while it fits.
- A vector is kept as one signed byte for each number, with one scale. What a file holds stays in the file.
- `Index.has` tells which passages have their vector already, by the hash of their words. `Index.put` keeps
  those that come without one.
- `Index.rename` follows a note that moved.
- `Index.open` gives nothing for a file that is not whole, or that is of another vault or another model.
  `Index.save` replaces it in one step, and only its owner can read it.
