# cryptopals

This repository contains my Rust solutions to some of the [cryptopals](https://cryptopals.com/) challenges.

## set1

This contains the set1 challenges. All challenges are self-contained and can be compiled using only "rustc", like so

```
rustc set1_challenge6.rs
```

The first challenge I've done both in Rust and in x86 assembly with FASM as my macroassembler. The x86 assembly solution calls "ExitProcess" at the end of execution and thus assumes it's being run under Windows, however that's the only win32 specific thing in it. To compile the x86 assembly solution one only has to install FASM and run (you should adjust for your executables' paths, of course):

```
.\FASM.EXE set1_challenge1.asm
```

Also, there is "bench.ps1" which is a simple PowerShell script that has served me well in measuring the runtime of my solutions. Using it to compare any two executables should be easy, just swap the .exe file paths in the cmd variables at the end.
