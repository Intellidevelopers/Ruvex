from flask import Flask

from api.blueprints import register_blueprints


def create_app() -> Flask:
    application = Flask(__name__)
    register_blueprints(application)
    return application


app = create_app()
