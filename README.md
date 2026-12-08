This repository contains my solutions to some really interesting problems, pubished from time to time at the websites below.

- [Advent of Code](https://adventofcode.com/)
- [Everybody Codes](https://everybody.codes)
- [Codyssi](https://www.codyssi.com/)
- [Flip Flop](https://flipflop.slome.org/)
- [LeetCode](https://leetcode.com/)

Jetbrains File Template:

```velocity
#set($site = "")
#set($group = "")
#set($folder = "")
#set($seg = "")
##
#foreach($seg in $DIR_PATH.split("/"))
    #set($site = $group)
    #set($group = $folder)
    #set($folder = $seg)
#end
##
#set($kind                  = $folder.replaceFirst('s$', ''))
#set($Kind                  = $kind.substring(0, 1).toUpperCase().concat($kind.substring(1)))
#set($NUMBER                = $TITLE.replaceFirst('.*Prologue.*', '1').replaceFirst('^[^0-9]*([0-9]+).*$', '$1'))
#set($HEADER                = $TITLE.replaceAll('^[-= ]+|[-= ]+$', ''))
#set($NAME_OF_PROBLEM       = $HEADER.replaceFirst('^.*?(: | - )', '').replaceFirst('!$', ''))
#set($INPUT                 = "input/$site/$group/${Kind.substring(0, 1)}$NUMBER")
use crate::${site}::${kind}::${Kind};

#if($site == "everybody_codes")
const INPUT: &str = "${INPUT}";
#else
const INPUT: &str = "${INPUT}.txt";
#end

pub struct ${Kind}${NUMBER};

impl ${Kind} for ${Kind}${NUMBER} {
    fn run(&self) {
#if($site == "flip_flop")
        println!("  │  ├─ ${HEADER}");
#else
        println!("  │  ├─ ${Kind} ${NUMBER} - ${NAME_OF_PROBLEM}");
#end

#if($site == "everybody_codes")
        let input = std::fs::read_to_string(format!("{INPUT}/P1.txt")).unwrap();
#else
        let input = std::fs::read_to_string(INPUT).unwrap();
#end

        println!("  │  │  ├─  Part 1: {}", );
#if($site == "advent_of_code")
        //println!("  │  │  └─  Part 2: {}", );
#else
        //println!("  │  │  ├─  Part 2: {}", );
        //println!("  │  │  └─  Part 3: {}", );
#end
    }
}
```

File name (RustRover builds it before `DIR_PATH` is set, so the letter comes from the title):

```velocity
${TITLE.replaceFirst('.*Codyssi.*', 'P').replaceFirst('^[^A-Za-z]*([A-Za-z]).*$', '$1').toUpperCase()}${TITLE.replaceFirst('.*Prologue.*', '1').replaceFirst('^[^0-9]*([0-9]+).*$', '$1')}
```

Create the file in a group's `days`, `problems`, `quests` or `puzzles` folder and paste the title from the website. Codyssi titles have no number, so put it in front: `3 Codyssi - Compass Calibration!`.

Then add `pub mod Dn;` to the folder's `mod.rs` and `&Dn::Dayn` to the group's `year.rs`, `challenge.rs` or `event.rs`.
