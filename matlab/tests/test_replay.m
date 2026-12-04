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
    seen = false(size(names));
    differences = 0;
    errors = 0;
    for index = 1:numel(lines) - 1
        fields = strsplit(lines{index}, '\t');
        assert(numel(fields) == 8 && strcmp(fields{1}, 'R'), 'Invalid R line');
        number = str2double(fields{3}) + 1;
        assert(number >= 1 && number <= numel(names) && fix(number) == number);
        name = names{number};
        seen(number) = true;
        try
            same = replay_row(name, fields);
        catch fault
            same = false;
            if differences < 10
                fprintf(2, 'Replay line %d %s: %s\n', index, name, fault.message);
            end
        end
        if ~same
            differences = differences + 1;
            if differences <= 10
                fprintf(2, 'Replay line %d %s (%s) differs\n', index, name, fields{4});
            end
        end
        errors = errors + (str2double(fields{7}) ~= 0);
    end
    count = numel(lines) - 1;
    fprintf('MATLAB replay: %d rows, %d errors, %d differences\n', count, errors, differences);
    assert(count == str2double(ending{1}), 'Replay count differs from END');
    assert(all(seen), 'A bound function has no fixture row');
    assert(differences == 0, 'Native fixture replay differs');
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
        if strcmp(fields{2}, 'f32')
            if ~isempty(args)
                assert(isa(result, 'single'));
            end
            % Constants without inputs have no precision selector in the public API.
            result = single(result);
        end
        bits = lower(num2hex(double(result)));
        bits = strjoin(cellstr(bits), ',');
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
