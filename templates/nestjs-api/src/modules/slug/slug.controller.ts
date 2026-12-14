import { BadRequestException, Controller, Get, Inject, Query } from "@nestjs/common";
import { SlugService } from "./slug.service";

@Controller("slug")
export class SlugController {
  constructor(@Inject(SlugService) private readonly service: SlugService) {}

  @Get()
  create(@Query("title") title?: string) {
    const slug = typeof title === "string" ? this.service.slugify(title) : "";
    if (!slug) {
      throw new BadRequestException("Provide a title containing letters or digits");
    }
    return { slug };
  }
}
