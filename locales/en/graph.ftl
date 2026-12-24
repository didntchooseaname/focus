graph-title = Graph
graph-empty = No notes to draw yet.
graph-stats =
    { $notes ->
        [one] { $notes } note
       *[other] { $notes } notes
    }, { $links ->
        [one] { $links } link
       *[other] { $links } links
    }
graph-filter-orphans = Orphans
graph-show-tags = Show tag nodes
graph-show-unresolved = Show unresolved links
graph-show-attachments = Show attachments
graph-find-node = Search a node
graph-force-repulsion = Repulsion
graph-force-distance = Link distance
graph-force-gravity = Gravity
graph-settling = Laying out the graph…
graph-node-degree =
    { $incoming ->
        [one] { $incoming } incoming link
       *[other] { $incoming } incoming links
    }, { $outgoing ->
        [one] { $outgoing } outgoing link
       *[other] { $outgoing } outgoing links
    }
graph-controls = Graph settings
graph-zoom-in = Zoom in
graph-zoom-out = Zoom out
graph-zoom-fit = Fit to view
graph-find-none = No node matches
graph-animate = Animate
graph-animate-preparing = Preparing the replay…
graph-animate-play = Play
graph-animate-pause = Pause
graph-animate-end = Full graph
graph-animate-speed = Replay speed: { $speed }
graph-animate-speed-half = 0.5x
graph-animate-speed-one = 1x
graph-animate-speed-two = 2x
graph-animate-speed-four = 4x
graph-alone = Nothing links to this note, and it links to nothing yet.
graph-no-note = Open a note to see what is around it.
graph-all-hidden = Every note is hidden by the filters.
graph-show-all = Show everything
graph-open-whole = Open the whole graph
graph-steps = Links around the note
graph-colors-root = At the root
graph-colors-others = Others
graph-group-hide = Hide { $name }
graph-group-show = Show { $name }
graph-find-place = { $at } of { $count }
graph-find-next = Next match
graph-find-only = Show only the matches
graph-node-links =
    { $count ->
        [one] { $count } link
       *[other] { $count } links
    }
graph-node-tag =
    { $count ->
        [one] On { $count } note
       *[other] On { $count } notes
    }
graph-node-missing =
    { $count ->
        [one] No such note yet, { $count } note links to it
       *[other] No such note yet, { $count } notes link to it
    }
graph-animate-time = Date in the replay
graph-node-reveal = Show in the files
graph-node-create = Create this note
