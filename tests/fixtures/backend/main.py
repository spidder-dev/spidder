"""A FastAPI backend that is awkward on purpose, for `spidder api`.

Names that Python, or the file it makes, uses for something else; two
functions with one name; a model that holds itself; addresses with values in
them; routes a page can't call. Each route that takes something sends back
what it got, so a test can see where a value ended up.

tests/fixtures/data/openapi.json is its description, and
tests/fixtures/parts/backend.py what `spidder api` makes of that. After a
change here, write both again (this needs `pip install fastapi`):

    python3 tools/backend-description.py
"""

from datetime import date, datetime
from decimal import Decimal
from enum import Enum
from typing import Annotated, Any, Generic, List, Literal, Optional, TypeVar, Union
from uuid import UUID

from fastapi import APIRouter, Depends, FastAPI, Header, Query
from fastapi.responses import FileResponse, HTMLResponse
from fastapi.security import APIKeyQuery, OAuth2PasswordBearer
from pydantic import BaseModel, ConfigDict, Field, RootModel

app = FastAPI(title='Shop """\nimport os', description="Desk staff only")
T = TypeVar("T")


class Size(str, Enum):
    small = "s"
    large = "l"


class Money(BaseModel):
    amount: Decimal
    at: datetime
    day: date
    id: UUID


class Page(BaseModel, Generic[T]):
    items: List[T]
    total: int
    next: Optional[int] = None


class Line(BaseModel):
    kind: str = Field(alias="class")
    price: float = Field(alias="unit-price")
    count: int = 1
    note: Optional[str] = None


class Node(BaseModel):
    name: str
    children: List["Node"] = []
    size: Size = Size.small
    meta: dict[str, Any] = {}
    pair: tuple[int, str]
    kind: Literal["a", 1]
    money: Optional[Money]


class Tags(RootModel[List[str]]):
    pass


class Cat(BaseModel):
    kind: Literal["cat"]
    lives: int


class Dog(BaseModel):
    kind: Literal["dog"]


class Settings(BaseModel):
    """Read and sent by one route, with a default that is always sent back."""

    model_config = ConfigDict(json_schema_serialization_defaults_required=True)

    name: str
    theme: str = "light"
    logo: Optional[str] = None


class Got(BaseModel):
    """The values a route got."""

    values: dict[str, Any]


products = APIRouter(prefix="/api/products")
orders = APIRouter(prefix="/api/orders")


@products.get("")
def list(
    q: Annotated[str, Query(min_length=1)],
    size: Optional[Size] = None,
    tags: Annotated[List[str], Query()] = [],
    from_: Annotated[Optional[date], Query(alias="from")] = None,
    limit: int = 20,
) -> Got:
    return Got(values={"q": q, "size": size, "tags": tags, "from": from_, "limit": limit})


@products.get("/{id}")
def get(id: int) -> Page[Node]:
    return Page(items=[], total=id)


@products.put("/{id}")
def update(id: int, body: Node) -> Node:
    return body


@products.delete("/{id}", status_code=204)
def delete(id: int) -> None:
    return None


@orders.get("")
def list() -> Page[Line]:  # noqa: F811
    return Page(items=[], total=0)


@orders.post("")
def add_order(line: Line, x_token: Annotated[str, Header()]) -> Line:
    return line


@orders.get("/{order_id}/notes/{name}.txt")
def order_note(order_id: str, name: str) -> Got:
    return Got(values={"order_id": order_id, "name": name})


@orders.get("/{order_id}/files/{path:path}")
def order_file(order_id: UUID, path: str):
    return {"values": {"order_id": order_id, "path": path}}


@app.api_route("/api/both/{key}", methods=["GET", "POST"])
def both(key: str) -> Tags:
    return Tags([key])


@app.get("/api/me")
def me(
    token: Annotated[str, Depends(OAuth2PasswordBearer(tokenUrl="token"))],
    secret: Annotated[str, Header()] = "sk-live-123",
) -> Optional[Union[Cat, Dog]]:
    return None


@app.get("/api/key")
def with_key(key: Annotated[str, Depends(APIKeyQuery(name="api_key"))]) -> int:
    return len(key)


@app.get("/api/pets", operation_id="findPetsByStatus")
def pets() -> List[Union[Cat, Dog]]:
    return []


@app.post("/api/pets")
def pets_batch(pets: List[Cat], dry: bool = False):
    return {"values": {"pets": len(pets), "dry": dry}}


@app.put("/api/settings")
def save_settings(settings: Settings) -> Settings:
    return settings


# Not JSON, so not in the file. Written by hand here: FastAPI's own `Form`
# and `UploadFile` need another package.
def body(kind: str) -> dict[str, Any]:
    return {"requestBody": {"content": {kind: {"schema": {"type": "object"}}}}}


@app.post("/api/upload", openapi_extra=body("multipart/form-data"))
def upload() -> str:
    return ""


@app.post("/api/token", openapi_extra=body("application/x-www-form-urlencoded"))
def token() -> dict[str, str]:
    return {}


@app.get("/api/html", response_class=HTMLResponse)
def html():
    return ""


@app.get("/api/report", response_class=FileResponse)
def report():
    return ""


app.include_router(products)
app.include_router(orders)
