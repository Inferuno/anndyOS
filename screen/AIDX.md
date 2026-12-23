# AIDX
A basic image format that uses indexed palletes

## Why?
I did not need extra bytes for colors in my images.
So instead of hunting for someone elses image format;
I decided to build my own:
`anndy index` (aidx).

## Features

A 2 line header:
```
AIDX <version#>
<width> <height>
<row of slots seperated by spaces>
```

each row has as many bytes as there is width.

Palette number 0 will always be transparent.

There is no converter or tool to write these yourself, they are done manually.

## Example

```
AIDX 1
4 4
0 1 1 0
1 2 2 1
0 1 1 0
```

The 1 here means that if I ever update it any files under the first version are fine.
