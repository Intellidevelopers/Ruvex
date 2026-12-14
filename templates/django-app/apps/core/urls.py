from django.urls import path

from .views import health, quote


urlpatterns = [
    path("health", health, name="health"),
    path("quote", quote, name="quote"),
]
