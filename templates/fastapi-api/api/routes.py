from fastapi import APIRouter, HTTPException

from .estimates import estimate


router = APIRouter()


@router.get("/health")
def health() -> dict[str, str]:
    return {"status": "ok"}


@router.get("/quote")
def quote(hours: str, rate: str) -> dict[str, str]:
    try:
        return {"amount": estimate(hours, rate)}
    except ValueError as error:
        raise HTTPException(status_code=400, detail=str(error)) from error
