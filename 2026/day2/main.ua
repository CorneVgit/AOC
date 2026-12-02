&fras (⊂ThisFileDir "/input.txt")
°□⊢⊜□⊸(¬∊"\r\n")
⊗ "roygbv"  # convert colors to numbers
⊂0          # add starting robot position
⊃(⧈-       # calculate distance between colors
  +1◿6-1   # handle 0 edge case
  /+       # sum to get answer for part 1
| ⍆        # sort
  °▽       # get occurrences and colors present in input
  ⊓(-1     # reduce to occurrences of moves between identical colors
    ×6/+   # sum moves between identical colors and multiply by 6 to get all distances between identical colors
  | ⊂6⇌↘1 # inverse the colors and make red 6 instead of 0
    ◿6⧈-  # calculate furthest distance between colors
    /+)    # sum
  +)       # add distances between identical and different colors together to get answer part 2
