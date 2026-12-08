from odoo import models


class SaleOrder(models.Model):
    _inherit = "sale.order"

    def update_from_dict(self, **post):
        # ok: ODS9501 (models are not controllers)
        self.write(post)
