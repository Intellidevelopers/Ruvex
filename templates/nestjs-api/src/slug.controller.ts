import { BadRequestException, Controller, Get, Query } from "@nestjs/common";
import { slugify } from "./services/slug";

@Controller("slug")
export class SlugController {
  @Get()
  create(@Query("title") title?: string) {
    const slug = typeof title === "string" ? slugify(title) : "";
    if (!slug) {
      throw new BadRequestException("Provide a title containing letters or digits");
    }
    return { slug };
  }
}
