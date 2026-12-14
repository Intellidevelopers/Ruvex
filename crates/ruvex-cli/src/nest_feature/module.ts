import { Module } from "@nestjs/common";
import { __Class__Controller } from "./__module__.controller";
import { __Class__Service } from "./__module__.service";

@Module({
  controllers: [__Class__Controller],
  providers: [__Class__Service],
})
export class __Class__Module {}
