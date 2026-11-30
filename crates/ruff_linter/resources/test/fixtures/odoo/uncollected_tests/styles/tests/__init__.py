from . import test_one, test_two
from . import (
    test_three,
)
from .test_four import TestFour
from .test_five.common import TestFive
from odoo.addons.styles.tests import test_six
from odoo.addons.styles.tests.test_seven import TestSeven
import odoo.addons.styles.tests.test_eight

try:
    from . import test_nine
except ImportError:
    pass
from . import test_ten as renamed
