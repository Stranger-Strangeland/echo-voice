// src/pill-main.ts
// Starts the recording pill window and connects it to the page.
import './ui/styles.css';
import { byId } from './ui/dom';
import { startPill } from './pill/pill';

startPill(byId('pill'));
