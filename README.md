# RustyChip8
A Chip8 interpreter created with Rust.

## Usage

`./RustyChip8 --program <path to chip8 program> --memory-size <size> --screen-size-x <size> --screen-size-y <size> --instructions-per-frame <value> --frames-per-second <value> --log-level <level>`

`--program` - The path to the Chip8 program.
`--memory-size` - The memory size to use for the program. Default is 4096 bytes.
`--screen-size-x` - The width of the screen. Default is 64, any other values are untested.
`--screen-size-y` - The height of the screen. Default is 32, any other values are untested.
`--instructions-per-frame` - The number of instructions to run per frame. Most Chip8 interpreters stick to around 11, so that's the default.
`--frames-per-second` - The number of times to update the screen per second.
`--log-level` - Verbosity of logs.