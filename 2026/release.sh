#!/bin/bash
cd day3
cargo build --release && /usr/bin/time -f "\n%U user\n%S system\n%E elapsed\n%P CPU\n(%Xkb text+%Dkb data %Mkb max)k" target/debug/day3
