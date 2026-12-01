&fras (⊂ThisFileDir "/input.txt")
⊜⋕(×⊙(⊸≠@\r)⊸≠@\n) # partition on newline and parse
⊕□⊸⊛               # classify and group equal IDs
⊏⍏⊸≡◇⧻            # sort groups by length
⊃(↙¯ 3|↙ 3)        # take 3 most and 3 least common groups
∩(/×≡◇⊢)           # multiply each unique ID for the 3 groups of each set
