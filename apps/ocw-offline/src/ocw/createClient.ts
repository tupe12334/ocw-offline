import { OCWClient } from 'ocw-sdk';
import { ExtendedOCWClient } from './extendedOcwClient';

export function createClient(): ExtendedOCWClient {
  return new OCWClient();
}
