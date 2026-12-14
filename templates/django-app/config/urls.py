from django.urls import include, path

from .features import FEATURE_APPS


urlpatterns = [
    path(prefix, include(f"{package}.urls"))
    for prefix, package in FEATURE_APPS
]
