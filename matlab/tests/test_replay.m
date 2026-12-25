function test_replay()
    % Replay every native fixture result through the public namespace.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_FLUID_FITTINGS_RESULTS');
    assert(~isempty(path), 'RICEMATH_FLUID_FITTINGS_RESULTS must name native fixture results');
    lines = strsplit(strtrim(fileread(path)), '\n');
    ending = regexp(lines{end}, '^END ([0-9]+)$', 'tokens', 'once');
    assert(~isempty(ending), 'Missing END count');
    names = ricemath.fluidfittings.functions();
    names = names(~ismember(names, {'version', 'functions'}));
    [whole, by_meter] = withdrawn_names();
    seen = ismember(names, whole);
    differences = 0;
    errors = 0;
    for index = 1:numel(lines) - 1
        fields = strsplit(lines{index}, '\t');
        assert(numel(fields) == 8 && strcmp(fields{1}, 'R'), 'Invalid R line');
        number = str2double(fields{3}) + 1;
        assert(number >= 1 && number <= numel(names) && fix(number) == number);
        name = names{number};
        if withdrawn_row(name, fields{5}, whole, by_meter)
            continue;
        end
        seen(number) = true;
        same = replay_row(name, fields);
        if ~same
            differences = differences + 1;
            if differences <= 10
                fprintf(2, 'Replay line %d %s (%s) differs\n', index, name, fields{4});
            end
        end
        errors = errors + (str2double(fields{7}) ~= 0);
    end
    count = numel(lines) - 1;
    fprintf('MATLAB replay: %d rows, %d status-coded rows, %d differences\n', ...
            count, errors, differences);
    assert(count == str2double(ending{1}), 'Replay count differs from END');
    assert(all(seen), 'A bound function has no fixture row');
    assert(differences == 0, 'Native fixture replay differs');
end

function [whole, by_meter] = withdrawn_names()
    % Read docs/withdrawn.txt: a name with [meters] is withdrawn for meters 3, 4 and 5 only.
    names = strsplit(strtrim(fileread('docs/withdrawn.txt')), '\n');
    whole = {};
    by_meter = {};
    for index = 1:numel(names)
        name = strtok(names{index}, sprintf('\t'));
        if any(name == '[')
            by_meter{end + 1} = name(1:find(name == '[', 1) - 1); %#ok<AGROW>
        else
            whole{end + 1} = name; %#ok<AGROW>
        end
    end
end

function skip = withdrawn_row(name, argument_field, whole, by_meter)
    % A row is skipped when docs/withdrawn.txt names its function, or its meter code.
    skip = ismember(name, whole);
    if ~skip && ismember(name, by_meter) && ~strcmp(argument_field, '-')
        first = hex2num(char(strtok(argument_field, ',')));
        skip = any(first == [3, 4, 5]);
    end
end

function same = replay_row(name, fields)
    % Decode optional values before hex conversion; '-' denotes no values.
    args = {};
    assert(ismember(fields{2}, {'f32', 'f64'}), 'Invalid precision');
    if ~strcmp(fields{5}, '-')
        values = hex2num(char(strsplit(fields{5}, ',')));
        if strcmp(fields{2}, 'f32')
            values = single(values);
        end
        args = num2cell(values(:)');
    end
    [result, fault] = feval(['ricemath.fluidfittings.', name], args{:});
    status = 0;
    detail = '-';
    bits = '-';
    if isempty(fault)
        % Constants without inputs have no precision selector in the public API.
        if strcmp(fields{2}, 'f32') && isempty(args)
            result = single(result);
        end
        bits = lower(num2hex(double(result)));
    else
        assert(isempty(result));
        status = fault.status;
        if ~isempty(fault.field)
            detail = fault.field;
        end
    end
    same = status == str2double(fields{7}) && strcmp(bits, fields{6}) && ...
           strcmp(detail, fields{8});
end

%!test
%! % Given native results, when replay runs, then every row matches bits/code/field.
%! test_replay();
%!test
%! % Given no results path, when replay runs, then name the missing variable.
%! original = getenv('RICEMATH_FLUID_FITTINGS_RESULTS');
%! cleanup = onCleanup(@() setenv('RICEMATH_FLUID_FITTINGS_RESULTS', original));
%! setenv('RICEMATH_FLUID_FITTINGS_RESULTS', '');
%! fail('test_replay()', 'RICEMATH_FLUID_FITTINGS_RESULTS');
