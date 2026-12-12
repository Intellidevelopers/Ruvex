from flask import Flask

from api.routes import routes


def create_app() -> Flask:
    application = Flask(__name__)
    application.register_blueprint(routes)
    return application


app = create_app()
