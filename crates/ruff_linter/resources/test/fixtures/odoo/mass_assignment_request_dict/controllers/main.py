import io

from odoo import _, http
from odoo.exceptions import ValidationError
from odoo.http import request
from odoo.addons.portal.controllers.portal import CustomerPortal

FORM_FIELDS = ("name", "vat")
FORM_FIELD_SET = frozenset({"name", "datas"})


class VulnerableController(CustomerPortal):
    @http.route("/a", type="json", auth="public")
    def public_create(self, **post):
        post["partner_id"] = 5
        # ruleid: ODS9501
        request.env["sale.order"].sudo().create(post)

    @http.route("/b", type="json", auth="user")
    def typed_dict_write(self, user_id: int, data: dict):
        user = request.env["res.users"].sudo().browse(user_id)
        vat = data.get("vat")
        if vat:
            data.update({"vat": vat.strip()})
        # ruleid: ODS9501
        user.write(data)

    @http.route("/c", type="json", auth="user")
    def spread_into_literal(self, **post):
        # ruleid: ODS9501
        request.env["x"].sudo().create({**post, "state": "draft"})

    @http.route("/d", type="json", auth="user")
    def create_from_kwargs(self, model_name, record_id, **kw):
        # ruleid: ODS9501
        partner = request.env["res.partner"].sudo().with_context(active_id=record_id).create(kw)
        return partner.id

    @http.route("/e", type="json", auth="user")
    def intermediate_variable(self, **post):
        values = dict(post)
        values["partner_id"] = 5
        # ruleid: ODS9501
        request.env["x"].sudo().create(values)

    @http.route("/f", type="json", auth="user")
    def nested_dict(self, line_id: int, **post):
        data = post.get("data", {})
        # ruleid: ODS9501
        request.env["res.partner.bank"].sudo().create(data)

    @http.route("/g", type="json", auth="user")
    def comprehension_over_values(self, **post):
        values = [item.get("attachment_values") for item in post.values()]
        # ruleid: ODS9501
        request.env["ir.attachment"].sudo().create(values)

    @http.route("/h", type="json", auth="user")
    def list_param_with_spread(self, attachments: list):
        vals_list = [
            {**attachment, "res_model": "account.move"} for attachment in attachments if attachment.get("name")
        ]
        # ruleid: ODS9501
        request.env["ir.attachment"].sudo().create(vals_list)

    @http.route("/i", type="json", auth="user")
    def untyped_data_param(self, data):
        # ruleid: ODS9501
        request.env["res.users"].sudo().create(data)

    @http.route("/j", type="http", auth="user")
    def prefix_filter_only(self, **post):
        vals = {key[5:]: value for key, value in post.items() if key.startswith("rep_")}
        # ruleid: ODS9501
        request.env["res.partner"].sudo().write(vals)

    def helper_with_post(self, prefix, post):
        vals = self._format_fields(post, prefix)
        partner = request.env["res.partner"].sudo().search([], limit=1)
        # ruleid: ODS9501
        partner.write(vals)

    @http.route("/k", type="json", auth="user")
    def typed_values_helper_chain(self, values: dict, command: str):
        self.update_account(values)

    def update_account(self, values: dict):
        account = request.env["res.partner.bank"].search([], limit=1)
        # ruleid: ODS9501
        account.write(values)


class SafeController(CustomerPortal):
    @http.route("/a", type="json", auth="user")
    def whitelist_comprehension(self, **post):
        vals = {key: value for key, value in post.items() if key in FORM_FIELDS}
        # ok: ODS9501
        request.env["x"].sudo().create(vals)

    @http.route("/b", type="json", auth="user")
    def whitelist_rebind(self, data: dict):
        data = {field: data[field] for field in FORM_FIELDS if field in data}
        # ok: ODS9501
        request.env["x"].sudo().write(data)

    @http.route("/c", type="json", auth="user")
    def whitelist_get_comprehension(self, **post):
        vals = {field: post.get(field) for field in FORM_FIELDS}
        # ok: ODS9501
        request.env["x"].sudo().create(vals)

    @http.route("/d", type="json", auth="user")
    def refuse_unknown_fields_helper(self, **post):
        self._check_form_fields(post)
        # ok: ODS9501
        request.env["x"].sudo().create(post)

    @http.route("/e", type="json", auth="user")
    def refuse_unknown_fields_inline(self, **post):
        unknown_fields = set(post) - set(FORM_FIELDS)
        if unknown_fields:
            raise ValidationError(_("Fields not allowed: %s", ", ".join(sorted(unknown_fields))))
        # ok: ODS9501
        request.env["x"].sudo().create(post)

    @http.route("/f", type="json", auth="user")
    def refuse_unknown_fields_keys(self, **post):
        if post.keys() - FORM_FIELD_SET:
            raise ValidationError(_("Fields not allowed"))
        # ok: ODS9501
        request.env["x"].sudo().create(post)

    @http.route("/g", type="json", auth="user")
    def fixed_keys_literal(self, **post):
        # ok: ODS9501
        request.env["x"].sudo().create({"name": post.get("name"), "vat": post.get("vat")})

    @http.route("/h", type="json", auth="user")
    def fixed_keys_from_scalars(self, record_id: int, **post):
        values = {
            "ref": post.get("ref"),
            "active": True,
        }
        # ok: ODS9501
        request.env["res.partner"].sudo().create(values)

    @http.route("/i", type="json", auth="user")
    def checked_comprehension(self, **post):
        values = [self._check_attachment_values(item.get("attachment_values")) for item in post.values()]
        # ok: ODS9501
        request.env["ir.attachment"].sudo().create(values)

    @http.route("/j", type="json", auth="user")
    def internal_values_only(self, record_id: int):
        values = {"state": "done"}
        # ok: ODS9501
        request.env["x"].sudo().browse(record_id).write(values)

    @http.route("/k", type="json", auth="user")
    def scalar_argument_to_write(self, record_id: int, **post):
        # ok: ODS9501
        request.env["x"].sudo().browse(record_id).write({"note": post.get("note")})

    def _prepare_values(self, partner, amount):
        values = {"partner_id": partner.id, "amount": amount}
        # ok: ODS9501
        return request.env["x"].sudo().create(values)

    @http.route("/l", type="json", auth="user")
    def buffer_write(self, **post):
        buffer = io.BytesIO()
        # ok: ODS9501
        buffer.write(post)

    @http.route("/m", type="json", auth="user")
    def file_handle_write(self, **post):
        with open("/tmp/out.bin", "wb") as handle:
            # ok: ODS9501
            handle.write(post)

    @http.route("/n", type="json", auth="user")
    def refuse_with_set_difference(self, **post):
        if set(post.keys()) - FORM_FIELD_SET:
            raise ValidationError(_("Fields not allowed"))
        # ok: ODS9501
        request.env["x"].sudo().create(post)

    @http.route("/o", type="json", auth="user")
    def refuse_with_issubset(self, **post):
        if not set(post).issubset(FORM_FIELD_SET):
            raise ValidationError(_("Fields not allowed"))
        # ok: ODS9501
        request.env["x"].sudo().create(post)

    @http.route("/p", type="json", auth="user")
    def refuse_with_any(self, **post):
        if any(key not in FORM_FIELD_SET for key in post):
            raise ValidationError(_("Fields not allowed"))
        # ok: ODS9501
        request.env["x"].sudo().create(post)

    @http.route("/q", type="json", auth="user")
    def prefix_only_helper(self, record_id: int, **post):
        values = self._sanitize_values(post)
        # ruleid: ODS9501
        request.env["x"].sudo().browse(record_id).write(values)

    def _sanitize_values(self, values):
        return {key: value for key, value in values.items() if key.startswith("x_")}


class KnownLimits(CustomerPortal):
    @http.route("/a", type="http", auth="user")
    def inline_dict_call(self, **post):
        # todook: ODS9501
        request.env["x"].sudo().create(dict(post, state="draft"))

    @http.route("/b", type="http", auth="user")
    def update_into_empty_dict(self, **post):
        values = {}
        values.update(post)
        # todook: ODS9501
        request.env["x"].sudo().create(values)

    @http.route("/c", type="http", auth="user")
    def request_params_are_not_followed(self):
        # todook: ODS9501
        request.env["x"].sudo().create(request.params)

    @http.route("/d", type="http", auth="user")
    def silenced(self, **post):
        request.env["x"].sudo().create(post)  # noqa: ODS9501

    @http.route("/e", type="http", auth="user")
    def deny_list_is_still_reported(self, **post):
        values = {key: value for key, value in post.items() if key not in ("id", "create_uid")}
        # ruleid: ODS9501
        request.env["x"].sudo().create(values)
