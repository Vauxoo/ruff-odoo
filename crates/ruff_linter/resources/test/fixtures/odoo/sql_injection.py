import psycopg2
from psycopg2 import sql

from odoo.tools import SQL


class TestModel:
    def injection_binop(self, cr, name, operator):
        # Flagged: values interpolated into the query text.
        cr.execute("SELECT id FROM res_partner WHERE name = '%s'" % name)
        self.env.cr.execute("SELECT id FROM res_partner WHERE name = '%s'" % (name,))
        self._cr.execute("SELECT %s FROM res_partner" % {"column": name})
        cr.execute("SELECT id FROM res_partner WHERE " + operator + " = 1")

    def injection_format_fstring(self, cr, name):
        # Flagged: .format and f-strings with non-constant values.
        cr.execute("SELECT id FROM res_partner WHERE name = '{}'".format(name))
        cr.execute("SELECT id FROM res_partner WHERE name = '{n}'".format(n=name))
        cr.execute(f"SELECT id FROM res_partner WHERE name = '{name}'")

    def injection_variable(self, cr, name):
        # Flagged: the query variable was built by interpolation.
        query = "SELECT id FROM res_partner WHERE name = '%s'" % name
        cr.execute(query)

    def injection_subscript_variable(self, cr, name, queries):
        # Flagged: same as injection_variable, but the query is stored in a subscript
        # target rather than a plain name.
        queries[0] = "SELECT id FROM res_partner WHERE name = '%s'" % name
        cr.execute(queries[0])

    def no_injection_parameters(self, cr, name):
        # Not flagged: values passed as query parameters.
        cr.execute("SELECT id FROM res_partner WHERE name = %s", (name,))
        cr.executemany("INSERT INTO res_partner (name) VALUES (%s)", [(name,)])

    def no_injection_private(self, cr):
        # Not flagged: self._table-style private attributes and helper methods.
        cr.execute("SELECT id FROM %s" % self._table)
        cr.execute("SELECT %s FROM %s" % (self._select(), self._table))
        cr.execute(f"SELECT id FROM {self._table}")
        cr.execute("SELECT id FROM {}".format(self._table))

    def no_injection_constants(self, cr):
        # Not flagged: constants can't be injected.
        cr.execute("SELECT id FROM res_partner WHERE name = '%s'" % "admin")
        query = "SELECT id FROM " + "res_partner"
        cr.execute(query)

    def no_injection_subscript_constant(self, cr, queries):
        # Not flagged: subscript target assigned a query built from constants.
        queries[0] = "SELECT id FROM " + "res_partner"
        cr.execute(queries[0])

    def no_injection_psycopg2(self, cr, name):
        # Not flagged: psycopg2.sql composes identifiers safely.
        cr.execute(sql.SQL("SELECT id FROM {}").format(sql.Identifier(self._table)))
        query = sql.SQL("SELECT id FROM {}").format(sql.Identifier(self._table))
        cr.execute(query)

    def no_injection_other_cursor(self, other, name):
        # Not flagged: not a known cursor expression.
        other.execute("SELECT id FROM res_partner WHERE name = '%s'" % name)


def post_init_hook(env):
    # Flagged: `env.cr` is the cursor of the environment Odoo hands to the hook.
    env.cr.execute("UPDATE res_partner SET active = %s" % env.context.get("active"))
    # Not flagged: the value goes in as a parameter.
    env.cr.execute("UPDATE res_partner SET active = %s", (True,))


class NestedVariables:
    def injection_nested_fstrings(self, request, where_sql, sortby, where_param):
        # Flagged: the SQL is assembled in variables through nested f-strings and only
        # reaches `execute` by name, together with query parameters.
        where_clause = where_sql.code
        extra_where_clause = ""
        table_subquery = f"""
        WITH sale_order AS (SELECT sale_order.* FROM sale_order WHERE {where_clause})
        """
        count_query = f"""
        {table_subquery}
        SELECT COUNT(*) FROM sale_order {extra_where_clause}
        """
        request.env.cr.execute(count_query, tuple(where_param))

    def injection_single_intermediate_variable(self, cr, where_sql, params):
        # Flagged: one intermediate variable between the untrusted value and `execute`.
        where_clause = where_sql.code
        query = f"SELECT id FROM sale_order WHERE {where_clause}"
        cr.execute(query, params)

    def injection_parameter_in_nested_variable(self, cr, sortby):
        # Flagged: `sortby` is a parameter of the method, so it is untrusted.
        order = f"ORDER BY {sortby}"
        query = f"SELECT id FROM sale_order {order}"
        cr.execute(query)

    def injection_inline_with_parameters(self, cr, name, params):
        # Flagged: interpolating the query is no safer because parameters follow.
        cr.execute(f"SELECT id FROM res_partner WHERE name = '{name}' AND id IN %s", params)

    def injection_augmented_assignment(self, cr, condition):
        # Flagged: the query is extended with an untrusted value.
        query = "SELECT id FROM sale_order WHERE active"
        query += " AND " + condition
        cr.execute(query)

    def injection_reassigned(self, cr, name):
        # Flagged: one of the assignments interpolates an untrusted value.
        extra = ""
        if name:
            extra = f"AND name = '{name}'"
        cr.execute(f"SELECT id FROM res_partner WHERE active {extra}")

    def no_injection_constant_chain(self, cr, params):
        # Not flagged: every variable in the chain holds constant text.
        extra_where_clause = ""
        if params:
            extra_where_clause = "WHERE sale_order.name ILIKE %s"
        table_subquery = "WITH sale_order AS (SELECT * FROM sale_order)"
        count_query = f"""
        {table_subquery}
        SELECT COUNT(*) FROM sale_order {extra_where_clause}
        """
        cr.execute(count_query, params)

    def no_injection_constant_variable(self, cr, params):
        # Not flagged: single intermediate variable holding a constant.
        columns = "id, name"
        query = "SELECT %s FROM res_partner" % columns
        cr.execute(query, params)

    def no_injection_private_in_chain(self, cr, params):
        # Not flagged: private attributes are allowed along the chain too.
        table = self._table
        query = f"SELECT id FROM {table} WHERE id IN %s"
        cr.execute(query, params)

    def no_injection_parameters_with_placeholders(self, cr, ids):
        # Not flagged: placeholders bound by the driver.
        query = "SELECT id FROM res_partner WHERE id IN %s"
        cr.execute(query, (tuple(ids),))

    def no_injection_odoo_sql(self, cr, name):
        # Not flagged: `odoo.tools.SQL` escapes its own parameters.
        condition = SQL("name = %s", name)
        query = SQL("SELECT id FROM res_partner WHERE %s", condition)
        cr.execute(query)
        cr.execute(SQL("SELECT id FROM res_partner WHERE name = %s", name))

    def no_injection_psycopg2_in_chain(self, cr, params):
        # Not flagged: `psycopg2.sql` objects interpolated through variables.
        table = sql.Identifier(self._table)
        query = sql.SQL("SELECT id FROM {}").format(table)
        cr.execute(query, params)

    def no_injection_psycopg2_join(self, cr, fields, params):
        # Not flagged: `sql.SQL(...).join(...)` composes psycopg2 objects.
        comparisons = [sql.SQL("{} = %s").format(sql.Identifier(f)) for f in fields]
        where_clause = sql.SQL(" AND ").join(comparisons)
        query = sql.SQL("SELECT id FROM res_partner WHERE {}").format(where_clause)
        cr.execute(query, params)

    def no_injection_conditional_fragments(self, cr, ids, params):
        # Not flagged: each branch of the conditional is constant text.
        query = f"""
            SELECT id FROM res_partner WHERE active
            {"AND id IN %s" if ids else ""}
        """
        cr.execute(query, params)

    def injection_conditional_fragment_with_value(self, cr, ids, name, params):
        # Flagged: one branch of the conditional interpolates an untrusted value.
        query = f"""
            SELECT id FROM res_partner WHERE active
            {f"AND name = '{name}'" if name else ""}
        """
        cr.execute(query, params)
