from ..tests import test_a
from ..tests.test_b import TestB
from openerp.addons.edge.tests import test_c
if True:
    from . import test_d


def never_called():
    from . import test_e
