from flask import Flask

from .core.routes import routes as core_blueprint
# ruvex:imports


def register_blueprints(app: Flask) -> None:
    app.register_blueprint(core_blueprint)
    # ruvex:features
