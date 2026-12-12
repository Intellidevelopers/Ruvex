import { Module } from "@nestjs/common";
import { HealthController } from "./health.controller";
import { SlugController } from "./slug.controller";

@Module({ controllers: [HealthController, SlugController] })
export class AppModule {}
