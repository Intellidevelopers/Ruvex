import { Module } from "@nestjs/common";
import { HealthModule } from "./modules/health/health.module";
import { SlugModule } from "./modules/slug/slug.module";

@Module({
  imports: [
    HealthModule,
    SlugModule,
    // ruvex:modules
  ],
})
export class AppModule {}
