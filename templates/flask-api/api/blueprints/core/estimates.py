from decimal import Decimal, InvalidOperation, ROUND_HALF_UP


def estimate(hours: str, rate: str) -> str:
    """Calculate a two-decimal quote using bounded non-negative inputs."""
    try:
        quantity, price = Decimal(hours), Decimal(rate)
        if not all(value.is_finite() and 0 <= value <= 1_000_000 for value in (quantity, price)):
            raise ValueError("Hours and rate must be between 0 and 1000000")
        total = (quantity * price).quantize(Decimal("0.01"), rounding=ROUND_HALF_UP)
    except InvalidOperation as exc:
        raise ValueError("Hours and rate must be decimal numbers") from exc
    return str(total)
