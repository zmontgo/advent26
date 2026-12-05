# Day 1

Day one provided a list of numbers and requires you to multiply the three most common numbers in that list together. For instance, in the following list:

1
1
3
7
6
6
3

The most common are 1, 3, and 6. Ergo, the answer is 6*3*1, which is 18.

The most naive solution would be to create a hashmap, insert or increment the count as the value, and then sort by value in descending order and multiply all the keys together. I did consider a B-tree for a short period of time, but because it sorts by key, rather than by value, and because even with Rust's improved BTreeMap implementation to account for cache misses and cut down on frequent allocations, there was no way that I could see to use it to be any more efficient than just a HashMap.

The only other solution I could think of was to take advantage of the fact that we need the multiplied numbers, rather than finding the individual numbers. Something in me suggests we can get rather clever here.

But, after thinking through some different ways to represent this problem mathematically, I decided to simply write both solutions using the naive solution I initially came up with.

On to the next day!
