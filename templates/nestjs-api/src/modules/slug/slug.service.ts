import { Injectable } from "@nestjs/common";
import { lowercaseWords } from "./words";

@Injectable()
export class SlugService {
  slugify(title: string): string {
    return lowercaseWords(title).join("-");
  }
}
