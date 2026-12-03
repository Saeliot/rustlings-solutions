<h1 align="center">Rustlings Solutions</h1>
<p align="center">🗣️ · <a href="README.md">português</a> · <a href="README.en.md">english</a>

<hr>

My solutions for the Rustlings project, with the goal of learning the language.

Topics covered:
- Declaration typing
- Shadowing
- Function returns
- `String::new` means that `new` is an associated function of `String`.
- Indexing a tuple is done like this: `<tuple>.<index>`. This differs from arrays, which use the syntax `<array>[<index>]`.
- I tried to destructure an array to create a vector using `vec![]`, but that didn't work; however, using `array.to_vec()` did the trick.
- Another way to convert an array into a vector is by using `map`: `input.iter().map(|element| element).collect()`. From the I/O of: `(input: &[i32]) -> Vec<i32>`. Is it elegant? Unfortunately, no...
- In `fill_vec(mut vec: Vec<i32>)`, the parameter `vec` does not need to be mutable at the point of input. It becomes mutable within the function scope. 🤯 Perhaps this is because we are creating a new declaration, passing the value by borrowing, and in doing so, the name can be assigned the `mut` modifier, since it is the name (the binding) that is being marked as mutable, not the underlying value itself.