from django.http import JsonResponse

from .estimates import estimate


def health(request):
    return JsonResponse({"status": "ok"})


def quote(request):
    try:
        amount = estimate(request.GET.get("hours", ""), request.GET.get("rate", ""))
    except ValueError as error:
        return JsonResponse({"error": str(error)}, status=400)
    return JsonResponse({"amount": amount})
