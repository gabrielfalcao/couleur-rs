#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Layer {
    BG,
    FG,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Node {
    Reset,
    Prefix,
    Color { rgb: Rgb, layer: Layer, contrast: Contrast },
    Text(String),
}
pub fn tag_to_nodes(tag: &str) -> Vec<Node> {
    if tag == "reset" {
        vec![Node::Reset]
    } else {
        Vec::new()
    }
}
pub fn parse(left: &str) -> Result<Vec<Node>, String> {
    let mut stream = left.to_string().chars().collect::<Vec<char>>();
    let mut result = Vec::<Node>::new();
    let mut current_tag = String::new();
    let len = stream.len();
    let mut in_tag = false;
    for (i, c) in stream.into_iter().enumerate() {
        if c == '{' {
            in_tag = true
        } else if in_tag && c != '}' {
            current_tag.push(c);
        } else if in_tag && c == '}' {
            result.extend(tag_to_nodes(&current_tag));
            current_tag = String::new();
            in_tag = false;
        } else {
            current_tag.push(c);
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_reset() -> Result<(), String> {
        let result = parse("{reset}")?;
        assert_eq!(result, vec![Node::Reset]);
        Ok(())
    }
    #[test]
    fn tag_to_nodes_color_fg() -> Result<(), String> {
        let result = parse("{fg:#91DB69")?;
        assert_eq!(
            result,
            vec![Node::Color {
                rgb: Rgb {
                    r: 145,
                    g: 219,
                    b: 105
                },
                layer: Layer::BG
            }]
        );
        Ok(())
    }
}

//
// color palette: resurrect-64
// #2E222F  \x1b[1;38;2;46;34;47m      46,  34,  47
// #3E3546  \x1b[1;38;2;62;53;70m      62,  53,  70
// #625565  \x1b[1;38;2;98;85;101m     98,  85, 101
// #966C6C  \x1b[1;38;2;150;108;108m  150, 108, 108
// #AB947A  \x1b[1;38;2;171;148;122m  171, 148, 122
// #694F62  \x1b[1;38;2;105;79;98m    105,  79,  98
// #7F708A  \x1b[1;38;2;127;112;138m  127, 112, 138
// #9BABB2  \x1b[1;38;2;155;171;178m  155, 171, 178
// #C7DCD0  \x1b[1;38;2;199;220;208m  199, 220, 208
// #FFFFFF  \x1b[1;38;2;255;255;255m  255, 255, 255
// #6E2727  \x1b[1;38;2;110;39;39m    110,  39,  39
// #B33831  \x1b[1;38;2;179;56;49m    179,  56,  49
// #EA4F36  \x1b[1;38;2;234;79;54m    234,  79,  54
// #F57D4A  \x1b[1;38;2;245;125;74m   245, 125,  74
// #AE2334  \x1b[1;38;2;174;35;52m    174,  35,  52
// #E83B3B  \x1b[1;38;2;232;59;59m    232,  59,  59
// #FB6B1D  \x1b[1;38;2;251;107;29m   251, 107,  29
// #F79617  \x1b[1;38;2;247;150;23m   247, 150,  23
// #F9C22B  \x1b[1;38;2;249;194;43m   249, 194,  43
// #7A3045  \x1b[1;38;2;122;48;69m    122,  48,  69
// #9E4539  \x1b[1;38;2;158;69;57m    158,  69,  57
// #CD683D  \x1b[1;38;2;205;104;61m   205, 104,  61
// #E6904E  \x1b[1;38;2;230;144;78m   230, 144,  78
// #FBB954  \x1b[1;38;2;251;185;84m   251, 185,  84
// #4C3E24  \x1b[1;38;2;76;62;36m      76,  62,  36
// #676633  \x1b[1;38;2;103;102;51m   103, 102,  51
// #A2A947  \x1b[1;38;2;162;169;71m   162, 169,  71
// #D5E04B  \x1b[1;38;2;213;224;75m   213, 224,  75
// #FBFF86  \x1b[1;38;2;251;255;134m  251, 255, 134
// #165A4C  \x1b[1;38;2;22;90;76m      22,  90,  76
// #239063  \x1b[1;38;2;35;144;99m     35, 144,  99
// #1EBC73  \x1b[1;38;2;30;188;115m    30, 188, 115
// #91DB69  \x1b[1;38;2;145;219;105m  145, 219, 105
// #CDDF6C  \x1b[1;38;2;205;223;108m  205, 223, 108
// #313638  \x1b[1;38;2;49;54;56m      49,  54,  56
// #374E4A  \x1b[1;38;2;55;78;74m      55,  78,  74
// #547E64  \x1b[1;38;2;84;126;100m    84, 126, 100
// #92A984  \x1b[1;38;2;146;169;132m  146, 169, 132
// #B2BA90  \x1b[1;38;2;178;186;144m  178, 186, 144
// #0B5E65  \x1b[1;38;2;11;94;101m     11,  94, 101
// #0B8A8F  \x1b[1;38;2;11;138;143m    11, 138, 143
// #0EAF9B  \x1b[1;38;2;14;175;155m    14, 175, 155
// #30E1B9  \x1b[1;38;2;48;225;185m    48, 225, 185
// #8FF8E2  \x1b[1;38;2;143;248;226m  143, 248, 226
// #323353  \x1b[1;38;2;50;51;83m      50,  51,  83
// #484A77  \x1b[1;38;2;72;74;119m     72,  74, 119
// #4D65B4  \x1b[1;38;2;77;101;180m    77, 101, 180
// #4D9BE6  \x1b[1;38;2;77;155;230m    77, 155, 230
// #8FD3FF  \x1b[1;38;2;143;211;255m  143, 211, 255
// #45293F  \x1b[1;38;2;69;41;63m      69,  41,  63
// #6B3E75  \x1b[1;38;2;107;62;117m   107,  62, 117
// #905EA9  \x1b[1;38;2;144;94;169m   144,  94, 169
// #A884F3  \x1b[1;38;2;168;132;243m  168, 132, 243
// #EAADED  \x1b[1;38;2;234;173;237m  234, 173, 237
// #753C54  \x1b[1;38;2;117;60;84m    117,  60,  84
// #A24B6F  \x1b[1;38;2;162;75;111m   162,  75, 111
// #CF657F  \x1b[1;38;2;207;101;127m  207, 101, 127
// #ED8099  \x1b[1;38;2;237;128;153m  237, 128, 153
// #831C5D  \x1b[1;38;2;131;28;93m    131,  28,  93
// #C32454  \x1b[1;38;2;195;36;84m    195,  36,  84
// #F04F78  \x1b[1;38;2;240;79;120m   240,  79, 120
// #F68181  \x1b[1;38;2;246;129;129m  246, 129, 129
// #FCA790  \x1b[1;38;2;252;167;144m  252, 167, 144
// #FDCBB0  \x1b[1;38;2;253;203;176m  253, 203, 176
