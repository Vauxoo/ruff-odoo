import importlib

importlib.import_module(".test_a", __name__)
from . import *
