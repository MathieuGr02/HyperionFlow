# HyperionFlow

![Version Badge](https://img.shields.io/badge/Version-rust%201.100.1-orange?style=flat)
[![License Info](http://img.shields.io/badge/License-MIT-brightgreen.svg)](https://github.com/MathieuGr02/HyperionFlow/blob/main/LICENSE)


HyperionFlow is a database integrated heterogeneous stream processing engine capable of handling streaming data and processing at the database layer

> [!WARNING]
> HyperionFlow is a research project and under heavy development. 
> Internal and external implementations are subject to changes and the system should only be used in an experimentation setting.

## Features

### Query language (QL)

The HyperionFlow QL provides a unified definition and algebraic layer on top of the underlying storage semantics.
The query language is compiled down to the underlying storage systems native QL.

The HyperionFlow QL is a pipeline based QL, read from top to bottom.
Each stage serves as the input for the next stage.
Stages are seperated by the pipe character `|>`

For example, the query

```
FROM SQL(raw)
|> FILTER SQL(value > 1)
|> WINDOW TUMBLING(col=_processing_time, size=10 SECONDS)
|> AGGREGATE AVG(value) AS avg_value BY __WINDOW__
|> PROJECT avg_value
FROM SQL(processed)
```

Can be thought of as the following pipeline

```
table[raw] -> filter[value > 1] -> agg[avg(value) -> avg_value, window] -> project[avg_value] -> table[processed]
```

#### FROM & INTO

The `FROM` clause specifies on which data the specified operations occur. 

```
FROM <identifier>(<target>)
```

The `INTO` clause specifies where the resulting data is written to.

```
INTO <identifier>(<target>)
```

> [!IMPORTANT]
> Both the `FROM` and `INTO` clause are required at the beginning and at the end of the query respectively.

The identifier specifies from which storage system the data comes from. Currently available identifiers are described [here](#identifiers)

#### PROJECT

```
PROJECT (<target> | <expr> AS <target>), ...
```

#### FILTER

```
FILTER (<expr> | <escaper>), ...
```

#### WINDOW

```
WINDOW COUNT(size=<int>)
```

```
WINDOW TUMBLE((col=<target>)?, size=<int>)
```

#### AGGREGATE

```
AGGREGATE (<target> | <expr> AS <target>), ... BY <target>, ...
```

#### Escaper

The QL also allows for escape definitions, allowing the definition of raw queries in the specific language. 

```
<identifier>(<raw-query>)
```

Currently available identifiers are described [here](#identifiers)

#### Identifiers

The currently supported identifiers are `SQL`, `MQL` and `CYPHER`

### Storage engines

#### sql

#### mql

#### cypher

### Event handlers

#### Apache Kafka


## License

[MIT License](LICENSE)
