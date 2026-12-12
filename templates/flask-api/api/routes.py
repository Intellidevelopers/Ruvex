from flask import Blueprint, jsonify, request

from .estimates import estimate


routes = Blueprint("api", __name__)


@routes.get("/health")
def health():
    return jsonify(status="ok")


@routes.get("/quote")
def quote():
    try:
        amount = estimate(request.args.get("hours", ""), request.args.get("rate", ""))
    except ValueError as error:
        return jsonify(error=str(error)), 400
    return jsonify(amount=amount)
