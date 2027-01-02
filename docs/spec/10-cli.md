# 10: Command-line interface

The package's `bin` is a single command. Run through npm it is `npx ua-parser-js`, and the package
names it `ua-parser-js`. A drop-in package should publish the same `bin` name. Everything below was
recorded by running the 2.0.11 command and treating it as a black box.

## 1. Choosing a mode

The **first** argument decides the mode:

| First argument | Mode |
|---|---|
| missing | Crash. 2.0.11 throws `TypeError: Cannot read properties of undefined (reading 'startsWith')` and exits 1. uasift may print usage and exit non-zero instead. Exit status 1 is the only part a caller can rely on. |
| does not start with `-` | **Arguments mode.** Every argument, including later ones that look like flags, is a UA. |
| `-h` or `--help` | **Help.** Prints the usage text and exits 0. Any later arguments are ignored. |
| any other string starting with `-` | **File mode.** Options are parsed strictly (section 3). |

## 2. Arguments mode

- Each argument is parsed with the extension set below, in the order given, in a single parser.
- The output is the array of full result objects:
  - It is printed as JSON with a **4-space indent**, followed by one newline.
  - Each object has the keys `ua, browser, cpu, device, engine, os`.
  - Undefined fields are left out, as with `JSON.stringify`.
- The exit status is 0.

The extensions are `Bots`, `Emails`, `ExtraDevices`, `InApps` and `Vehicles` (02-extensions.md), and
the core rules sit behind them. So `curl/8.0` gives `type: "cli"`, `Googlebot/2.1` gives
`type: "crawler"`, `Thunderbird/115.0` gives `type: "email"`, and an Instagram in-app UA gives
`type: "inapp"`.

Each UA is left-trimmed and cut to 500 characters, as in the library (01-api §3). `'  lead'` gives
`"ua": "lead"`, and `' '` gives `"ua": ""`.

Example:

```
$ ua-parser-js 'curl/8.0'
[
    {
        "ua": "curl/8.0",
        "browser": {
            "name": "curl",
            "version": "8.0",
            "major": "8",
            "type": "cli"
        },
        "cpu": {},
        "device": {},
        "engine": {},
        "os": {}
    }
]
```

## 3. File mode

The options are:

| Option | Meaning |
|---|---|
| `-i <path>`, `--input-file <path>`, `--input-file=<path>` | Input file (required). |
| `-o <path>`, `--output-file <path>`, `--output-file=<path>` | Output file (optional). |

Options are parsed in Node `util.parseArgs` strict style. The errors are Node's own: they are
`TypeError`s with these codes, the process exits 1, and the message goes to stderr.

| Situation | Code and message |
|---|---|
| unknown option, including `-h` that is not first, `--version` and `-x` | `ERR_PARSE_ARGS_UNKNOWN_OPTION`: `Unknown option '<opt>'` |
| any positional argument, including a lone `-` | `ERR_PARSE_ARGS_UNEXPECTED_POSITIONAL`: `Unexpected argument '<arg>'. This command does not take positional arguments` |
| `-i` with no value | `ERR_PARSE_ARGS_INVALID_OPTION_VALUE`: `Option '-i, --input-file <value>' argument missing` |

If an option is repeated, the last one wins.

Checks after parsing, in this order:

1. If there is no input file, or it is the empty string, print `Input file must be present` and exit 1.
2. If the input path does not exist, print `Input file not found: <path>` and exit 1. `<path>` is the
   resolved absolute path.
3. If the input path is a directory, the run fails with `EISDIR` and exits non-zero. The opening `[`
   may already have been written.

**Path resolution.** Relative paths, for both input and output, are resolved against the directory
that **contains the CLI script**, not the current working directory. So `-o rel-out.json` writes into
the package's `script/` folder. This is a 2.0.11 quirk.

**Reading lines.** The file is read line by line, with Node `readline` semantics:

- `\n` and `\r\n` both end a line.
- A final line without a newline still counts.
- A final newline does not create an extra empty line.
- Empty lines in the middle, and a trailing empty line before a final newline (`"x\n\n"`), produce
  an entry whose `ua` is `""`.
- An empty file has zero lines.

Each line is parsed as in arguments mode, with the same extensions and the same left trim.

**Output.** The output is:

- `[` and a newline;
- then the objects, each serialised with a 4-space indent starting at column 0, separated by `,` and
  a newline;
- then a newline and `]`, with **no** final newline.

An empty file therefore gives exactly `[\n\n]`.

**Where the output goes.**

- Without `-o`, it goes to stdout and the exit status is 0.
- With `-o`, it is written to the file, byte-for-byte identical to the stdout form. stdout then gets
  four lines:

```
Done!
Number of lines found: <n>
Task finished in: <elapsed>ms
Output written to: <absolute output path>
```

`<elapsed>` is a wall-clock time with three decimals, for example `43.274ms`. It is not deterministic,
and tests must not compare it.

## 4. Help text

`-h` or `--help` as the first argument prints exactly these four lines and exits 0:

```
Usage: npx ua-parser-js <string>
   or  npx ua-parser-js --input-file <filepath> [--output-file <filepath>]
-i, --input-file
-o, --output-file
```

## Not determined

- When an input directory fails, whether the opening `[` reaches stdout depends on timing.
- Behaviour on non-UTF-8 input files was not probed.
