export type GuideSection = {
  id: string;
  title: string;
  route: string;
  target: string;
  tour: string;
  paragraphs: string[];
  commands?: { label: string; code: string }[];
};

export const guideSections: GuideSection[] = [
  {
    id: "overview",
    title: "See the workspace",
    route: "/overview",
    target: "overview-heading",
    tour: "This is one lakehouse. init already loaded analytics.example_events with two rows: event_id and email. The tour follows that table through a branch, a query, a diff, and the rules an agent cannot break.",
    paragraphs: [
      "Overview is the workspace init created. The name, storage, and schema versions come from project.yaml and context.yaml.",
      "project.yaml says where the data lives and who may write production. context.yaml holds the business meaning: domains, column notes, metrics, and PII tags. On the seed table, email is tagged pii: true.",
    ],
  },
  {
    id: "branch",
    title: "Branch before you change data",
    route: "/explorer",
    target: "create-branch",
    tour: "A branch is a named set of Iceberg snapshot pointers, so creating one leaves the table files where they are. main is production. Type feat/mrr, create it from the current branch, then pick it in the header. The name is written to branches.txt.",
    paragraphs: [
      "A branch is a named set of Iceberg snapshot pointers. Creating one leaves the table files where they are. main is the production branch. The name is written to branches.txt.",
      "In Explorer, type a name such as feat/mrr and create it from the current branch. Then choose that branch in the header. Every SQL query, diff, and notebook follows the header selection.",
    ],
    commands: [
      {
        label: "CLI",
        code: "broadsword branch create feat/mrr\nbroadsword branch list",
      },
    ],
  },
  {
    id: "sql",
    title: "Query the branch you are on",
    route: "/sql",
    target: "sql-run",
    tour: "The editor is already pointed at analytics.example_events. Run it and you should see two rows. A write on a feature branch stays off main until you merge.",
    paragraphs: [
      "The SQL workbench runs against the branch in the header. The editor starts on the seed table.",
      "Run SELECT * FROM analytics.example_events and you should see two rows. A write on a feature branch stays off main until you merge.",
    ],
    commands: [
      {
        label: "SQL",
        code: "SELECT * FROM analytics.example_events",
      },
    ],
  },
  {
    id: "diff",
    title: "Read the diff before you merge",
    route: "/diff",
    target: "diff-heading",
    tour: "Diff compares the header branch with main: which tables moved, and which rows were added or removed. On main this page asks you to switch. On a feature branch you see the delta before you merge.",
    paragraphs: [
      "Diff compares the header branch with main. It lists tables whose snapshot moved, then the rows added or removed.",
      "On main the page asks you to switch to a feature branch. In the sample workspace, feat/mrr already has analytics.mrr ahead of main, so the row delta is visible as soon as you switch.",
    ],
    commands: [
      {
        label: "CLI",
        code: "broadsword diff feat/mrr\nbroadsword branch merge feat/mrr --into main",
      },
    ],
  },
  {
    id: "guardrails",
    title: "These rules hold for agents",
    route: "/governance",
    target: "governance-heading",
    tour: "An agent session cannot write main. Columns tagged pii: true, here email, are masked for the agent role. The MCP address on this page is what you give Cursor or Claude. The engineer role can write main and can see PII.",
    paragraphs: [
      "Governance is the door for agents. An agent session cannot write main. Columns tagged pii: true are masked for the agent role. On the seed data, that column is email.",
      "Queries also stop at the timeout and byte-scan limits from project.yaml. Connect Cursor or Claude with broadsword mcp, or at http://127.0.0.1:8080/mcp. The engineer role can write main and can see PII.",
    ],
    commands: [
      {
        label: "MCP",
        code: "broadsword mcp",
      },
    ],
  },
];

export const TOUR_STORAGE_KEY = "broadsword.tour.completed";
