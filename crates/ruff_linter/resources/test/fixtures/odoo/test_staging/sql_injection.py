from odoo.tools import SQL  # noqa: F401


def set_defaults(env, columns):
    # Not flagged: `test_staging` is never installed in production, so the columns come
    # from the staging setup itself.
    env.cr.execute(f"UPDATE res_company SET {', '.join(f'{name} = %s' for name in columns)}")
