I will inspect the repository plan and WebAssembly lint baseline.
I will refactor only the assigned WebAssembly sites and shrink their lint baseline.
I will preserve signatures, arithmetic order, and fixture data.
I will run focused Rust checks and the declared project gate before handing in.
Initial workspace clippy passed with eight WebAssembly exceptions; removing them exposed the expected failures. Refactoring checked decoding and extracting dispatch helpers now.
