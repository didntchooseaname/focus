#!/usr/bin/env bash
source "$(dirname "$0")/window.sh"
other_half() { ask 'go to the other side'; }
start "$vault"
open_note alpha
ask 'split right'
at_end ' Un.'
other_half
at_end ' Deux.'
other_half
at_end ' Trois.'
becomes "both halves write in the note" Projets/Alpha.md '# Alpha\n\nUn.\n\n## Plan\n\nDeux. Un. Deux. Trois.\n'
other_half
type_in -M ctrl -k z -m ctrl
becomes "one undo takes back what was written last, in the other half" Projets/Alpha.md '# Alpha\n\nUn.\n\n## Plan\n\nDeux. Un. Deux.\n'
look undo
type_in -M ctrl -k z -m ctrl -s 200 -M ctrl -k z -m ctrl
becomes "three undo take back the three steps" Projets/Alpha.md '# Alpha\n\nUn.\n\n## Plan\n\nDeux.\n'
other_half
type_in -M ctrl -M shift -k z -m shift -m ctrl
becomes "a step comes back from the first half" Projets/Alpha.md '# Alpha\n\nUn.\n\n## Plan\n\nDeux. Un.\n'
end
