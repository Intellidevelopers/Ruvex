import { BadRequestException, Body, Controller, Get, Inject, Post } from "@nestjs/common";
import { __Class__Service } from "./__module__.service";

@Controller("api/v1/__module__")
export class __Class__Controller {
  constructor(@Inject(__Class__Service) private readonly service: __Class__Service) {}

  @Get()
  list() {
    return this.service.list();
  }

  @Post()
  create(@Body("name") name: unknown) {
    if (typeof name !== "string" || !name.trim() || name.trim().length > 120) {
      throw new BadRequestException("Provide a name between 1 and 120 characters.");
    }
    return this.service.create(name.trim());
  }
}
