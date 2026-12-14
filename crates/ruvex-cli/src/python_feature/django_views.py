from django.http import JsonResponse
from django.views.decorators.http import require_GET

from .service import preview


@require_GET
def preview_title(request):
    try:
        return JsonResponse(preview(request.GET.get("title", "")))
    except ValueError as error:
        return JsonResponse({"error": str(error)}, status=400)
