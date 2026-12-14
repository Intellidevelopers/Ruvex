from fastapi import APIRouter

from .core.routes import router as core_router
# ruvex:imports

router = APIRouter()
router.include_router(core_router)
# ruvex:features
