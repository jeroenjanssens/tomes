---
jupytext:
  text_representation:
    format_name: myst
kernelspec:
  name: python3
  display_name: Python 3
---

# Code

(numbers)=
## Numbers

Python adds numbers:

```{code-cell} python
30 + 12
```

It prints, too:

```{code-cell} python
# Say hello
for i in range(3):
    print(f"hello {i}")
```

## A table

```{code-cell} python
from IPython.display import HTML
HTML("<table><thead><tr><th>Tool</th><th>Version</th></tr></thead><tbody><tr><td>jq</td><td>1.8.1</td></tr></tbody></table>")
```

See {ref}`numbers`.

## Colors and images

```{code-cell} python
print("\x1b[31mred\x1b[0m and \x1b[1;32mbold green\x1b[0m")
```

```{code-cell} python
from IPython.display import SVG
SVG(filename="circle.svg")
```
