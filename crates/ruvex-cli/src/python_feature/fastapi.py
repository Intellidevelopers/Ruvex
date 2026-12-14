from fastapi import APIRouter, HTTPException

from .service import preview


router = APIRouter(tags=["__slug__"])


@router.get("/preview")
def preview_title(title: str) -> dict[str, str]:
    try:
        return preview(title)
    except ValueError as error:
        raise HTTPException(status_code=422, detail=str(error)) from error
