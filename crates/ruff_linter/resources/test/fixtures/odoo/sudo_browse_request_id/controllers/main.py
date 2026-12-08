from odoo import http
from odoo.exceptions import AccessError, NotFound
from odoo.http import request
from odoo.tools import consteq
from odoo.addons.portal.controllers.portal import CustomerPortal


class VulnerablePortal(CustomerPortal):
    @http.route("/my/orders/<int:order_id>", type="http", auth="user")
    def route_param(self, order_id: int, **kw):
        # ruleid: ODS9502
        order = request.env["sale.order"].sudo().browse(order_id)
        return request.render("tpl", {"order": order})

    @http.route("/my/orders/send", type="json", auth="user")
    def route_param_untyped(self, order_id):
        # ruleid: ODS9502
        order = request.env["sale.order"].sudo().browse(order_id)
        if not order:
            raise NotFound
        order.action_quotation_send()

    @http.route("/my/partners/change", type="json", auth="user")
    def route_kwargs(self, **kwargs):
        partner_id = int(kwargs.get("partner_id", False))
        # ruleid: ODS9502
        partner = request.env["res.partner"].sudo().browse(partner_id).exists()
        if not partner:
            raise NotFound
        return partner.credit

    def helper_with_sudo_env(self, move_id, **kw):
        move_model = request.env["account.move"].sudo()
        # ruleid: ODS9502
        move = move_model.browse(move_id)
        return move

    def helper_with_context(self, user_id):
        # ruleid: ODS9502
        return request.env["res.users"].sudo().with_context(active_test=False).browse(user_id)

    @http.route("/my/lines/<int:line_id>/unlink", type="json", auth="user")
    def route_with_group_check_only(self, line_id: int, key: str):
        self.ensure_portal_admin_access()
        # ruleid: ODS9502
        line = request.env["sale.order.line"].sudo().browse(line_id)
        line.write({key: False})

    @http.route("/my/orders/<int:order_id>/quiet", type="http", auth="user")
    def silenced(self, order_id: int):
        order = request.env["sale.order"].sudo().browse(order_id)  # noqa: ODS9502
        return request.render("tpl", {"order": order})


class SafePortal(CustomerPortal):
    @http.route("/my/banks/<int:bank_id>", type="http", auth="user")
    def search_with_user_rights(self, bank_id: int):
        # ok: ODS9502
        bank = request.env["res.partner.bank"].search([("id", "=", bank_id)], limit=1)
        if not bank:
            raise NotFound
        return request.render("tpl", {"bank": bank})

    @http.route("/my/documents/<int:document_id>", type="http", auth="user")
    def document_check_access(self, document_id: int, access_token=None):
        # ok: ODS9502
        document_sudo = self._document_check_access("sale.order", document_id, access_token)
        return request.render("tpl", {"document": document_sudo})

    @http.route("/my/records/<int:record_id>", type="http", auth="user")
    def browse_then_check_access_rule(self, record_id: int):
        # ok: ODS9502
        record = request.env["sale.order.line"].sudo().browse(record_id)
        record.sudo(False).check_access_rule("read")
        return request.render("tpl", {"record": record})

    @http.route("/my/records/<int:record_id>/rights", type="http", auth="user")
    def browse_then_check_access_rights(self, record_id: int):
        # ok: ODS9502
        record = request.env["sale.order.line"].sudo().browse(record_id)
        record.sudo(False).check_access_rights("read")
        return request.render("tpl", {"record": record})

    @http.route("/my/records/<int:record_id>/check", type="http", auth="user")
    def browse_then_check_access(self, record_id: int):
        # ok: ODS9502
        record = request.env["sale.order.line"].sudo().browse(record_id)
        record.sudo(False).check_access("read")
        return request.render("tpl", {"record": record})

    @http.route("/my/records/<int:record_id>/check-if", type="http", auth="user")
    def browse_then_check_access_in_condition(self, record_id: int):
        # ok: ODS9502
        record = request.env["sale.order.line"].sudo().browse(record_id)
        if not record.sudo(False).check_access("read", raise_exception=False):
            raise NotFound
        return request.render("tpl", {"record": record})

    @http.route("/my/orders/<int:order_id>/consteq", type="http", auth="public")
    def browse_then_consteq(self, order_id: int, access_token=None):
        # ok: ODS9502
        order = request.env["sale.order"].sudo().browse(order_id)
        if not consteq(access_token or "", order.access_token or ""):
            raise NotFound
        return request.render("tpl", {"order": order})

    @http.route("/my/orders/<int:order_id>/consteq-positive", type="http", auth="public")
    def browse_then_consteq_positive(self, order_id: int, access_token=None):
        # ok: ODS9502
        order = request.env["sale.order"].sudo().browse(order_id)
        if consteq(access_token or "", order.access_token or ""):
            return request.render("tpl", {"order": order})
        raise NotFound

    @http.route("/my/orders/<int:order_id>/portal-token", type="http", auth="public")
    def browse_then_check_access_token(self, order_id: int, access_token=None):
        # ok: ODS9502
        order = request.env["sale.order"].sudo().browse(order_id)
        if not order.check_access_token(access_token):
            raise NotFound
        return request.render("tpl", {"order": order})

    @http.route("/my/orders/<int:order_id>/portal-token-positive", type="http", auth="public")
    def browse_then_check_access_token_positive(self, order_id: int, access_token=None):
        # ok: ODS9502
        order = request.env["sale.order"].sudo().browse(order_id)
        if order.check_access_token(access_token):
            return request.render("tpl", {"order": order})
        raise NotFound

    @http.route("/my/orders/<int:order_id>/own", type="http", auth="user")
    def browse_then_compare_owner(self, order_id: int):
        # todook: ODS9502
        order = request.env["sale.order"].sudo().browse(order_id).exists()
        if order.partner_id.commercial_partner_id != request.env.user.commercial_partner_id:
            raise NotFound
        return order

    @http.route("/my/orders/<int:order_id>/owner-helper", type="json", auth="user")
    def browse_then_owner_helper(self, order_id: int):
        # todook: ODS9502
        order = request.env["sale.order"].sudo().browse(order_id).exists()
        self._check_order_owner(order.partner_id)
        return order.id

    @http.route("/my/records/<int:record_id>/raise", type="json", auth="user")
    def browse_then_access_error(self, record_id: int):
        # ok: ODS9502
        record = request.env["sale.order.line"].sudo().browse(record_id)
        if record.order_partner_id != request.env.user.partner_id:
            raise AccessError("denied")
        return record.id

    @http.route("/my/records/<int:record_id>/plain", type="json", auth="user")
    def browse_without_sudo(self, record_id: int):
        # ok: ODS9502
        return request.env["sale.order.line"].browse(record_id).name

    @http.route("/my/records/<int:record_id>/back-to-user", type="json", auth="user")
    def sudo_false_is_the_user(self, record_id: int):
        # ok: ODS9502
        return request.env["sale.order.line"].sudo(False).browse(record_id).name

    def sudo_browse_of_internal_id(self, order):
        move_id = order.action_create_invoice()["res_id"]
        # todook: ODS9502
        return request.env["account.move"].sudo().browse(move_id)


class NotAController:
    def model_method(self, record_id):
        # ok: ODS9502 (a plain class is not a controller; semgrep marks it)
        return self.env["sale.order.line"].sudo().browse(record_id)
