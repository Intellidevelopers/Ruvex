from django.urls import path

from .views import preview_title


app_name = "__module__"
urlpatterns = [
    path("preview", preview_title, name="preview"),
]
