export interface TemplateField {
  key: string;
  label: string;
  type: string;
  default?: string;
  min?: number;
  max?: number;
  step?: number;
  accept?: string[];
  /** Editable from the remote control (only if the template is remote too). */
  remote?: boolean;
}

export interface TemplateInfo {
  id: string;
  name: string;
  path: string;
  folder: string;
  fields: TemplateField[];
  /** Available on the remote control. */
  remote?: boolean;
}

export interface Manifest {
  templates: TemplateInfo[];
  folders: string[];
}
