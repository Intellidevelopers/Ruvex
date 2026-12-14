from flask import Blueprint, jsonify, request

from .service import preview


blueprint = Blueprint("__module__", __name__)


@blueprint.get("/preview")
def preview_title():
    try:
        return jsonify(preview(request.args.get("title", "")))
    except ValueError as error:
        return jsonify(error=str(error)), 400
