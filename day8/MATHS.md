Let `S(n)` be the `n`th character of the generated string.

Let `L(r)` be the length of the generated string after round `r`.

`L(r)=L(r-1)+r` so `L(r)=L(0) + r(r+1)/2` where `L0` is the length of the seed

For `n<L` we have `S(n)` is determined by the seed.

Otherwise, in round `r` for `i<r` we set `S(L(r-1)+i)=S(r*2-2-i)`

So `S(L0+r(r-1)/2+i)=S(r*2-2-i)`

So the algorithm for finding `S(n)` is:
1. Let `n' = n - L0`
2. Let `r` be the largest s.t. `r(r-1)/2 <= n'`
3. Let `i = n' - r(r-1)/2`
4. Compute `S(r*2-2-i)` recursively

To compute `r`, need to solve a quadratic `r^2-r-2n'=0` and take the floor.
