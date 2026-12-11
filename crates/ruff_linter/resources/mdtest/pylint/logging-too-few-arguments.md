# `logging-too-few-arguments` (`PLE1206`)

```toml
target-version = "py315"
lint.select = ["PLE1206"]
lint.pylint.allow-dunder-method-names = ["__special_custom_magic__"]
```

## Logging format arguments

Ruff checks the number of positional arguments against the placeholders in a logging format string.
It recognizes qualified logging functions and functions imported directly from `logging`.

```py
import logging

# snapshot: logging-too-few-arguments
logging.warning("Hello %s %s", "World!")
```

```snapshot
error[PLE1206]: Not enough arguments for `logging` format string
 --> src/mdtest_snippet.py:4:1
  |
4 | logging.warning("Hello %s %s", "World!")
  | ^^^^^^^^^^^^^^^
```

Calls with matching arguments or unsupported argument forms are accepted. A similarly named
function from another module is also accepted.

```py
# do not handle calls with kwargs (like pylint)
logging.warning("Hello %s", "World!", "again", something="else")

logging.warning("Hello %s", "World!")

# a call without any args is reported too: nothing interpolates the term, so the
# conversion (a `% d` here, space flag included) reaches the log verbatim
logging.info("100% dynamic")  # error: [logging-too-few-arguments] "Not enough arguments for `logging` format string"

# do not handle calls with *args
logging.error("Example log %s, %s", "foo", "bar", "baz", *args)

# do not handle calls with **kwargs
logging.error("Example log %s, %s", "foo", "bar", "baz", **kwargs)

# do not handle keyword arguments
logging.error("%(objects)d modifications: %(modifications)d errors: %(errors)d")

logging.info(msg="Hello %s")

logging.info(msg="Hello %s %s")

import warning

warning.warning("Hello %s %s", "World!")


from logging import error, info, warning

# snapshot: logging-too-few-arguments
warning("Hello %s %s", "World!")
```

```snapshot
error[PLE1206]: Not enough arguments for `logging` format string
  --> src/mdtest_snippet.py:35:1
   |
35 | warning("Hello %s %s", "World!")
   | ^^^^^^^
```

```py
# do not handle calls with kwargs (like pylint)
warning("Hello %s", "World!", "again", something="else")

warning("Hello %s", "World!")

# a call without any args is reported too (see above)
info("100% dynamic")  # error: [logging-too-few-arguments] "Not enough arguments for `logging` format string"

# do not handle calls with *args
error("Example log %s, %s", "foo", "bar", "baz", *args)

# do not handle calls with **kwargs
error("Example log %s, %s", "foo", "bar", "baz", **kwargs)

# do not handle keyword arguments
error("%(objects)d modifications: %(modifications)d errors: %(errors)d")

info(msg="Hello %s")

info(msg="Hello %s %s")

# the format string may be wrapped in an Odoo translation call, which leaves the
# interpolation to the logging call itself
logging.warning(_("Hello %s %s"), "World!")  # error: [logging-too-few-arguments] "Not enough arguments for `logging` format string"

logging.warning(_("Hello %s"), "World!")

logging.warning(_("Hello %s %s"))  # error: [logging-too-few-arguments] "Not enough arguments for `logging` format string"

logging.warning(self.env._("Hello %s %s"))  # error: [logging-too-few-arguments] "Not enough arguments for `logging` format string"

# a translation call given its own values interpolates them itself, so the
# `translation-*` checks own it and the logging call is left alone
logging.warning(_("Hello %s %s", "World!"))

logging.warning(_("Hello %s %s") % ("World!", "again"))
```
